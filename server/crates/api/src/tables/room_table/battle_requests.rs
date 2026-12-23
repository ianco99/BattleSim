use std::collections::BTreeMap;

use content::ContentLibrary;
use content::monsters::MonsterDefinition;
use rules::battlefields::Position;
use rules::combat::{Battle, BattlePhase, DungeonMasterCommand, Intent, RuleViolation};
use rules::combatants::{CombatantID, CreatureSize, SideID, StatBlock};

use crate::rooms::{RoomMember, RoomRole};
use crate::tables::{
    Audience, BattleLog, BattlefieldSettings, ClaimRequest, ClaimSubject, CombatantController,
    CombatantFeature, CombatantRecord, FreeSpaceFinder, LoadedCreature, RoomTable, TableChange,
    TableProblem,
};

impl RoomTable {
    const MAXIMUM_COMBATANTS: usize = 80;
    const MAXIMUM_MONSTERS_AT_ONCE: u32 = 20;

    pub(super) fn submit_intent(
        &mut self,
        member: &RoomMember,
        intent: Intent,
    ) -> Result<Vec<TableChange>, TableProblem> {
        self.require_control(member, intent.actor_id())?;
        if let Err(violation) = self.battle.submit(intent) {
            return Err(self.explain(&violation, Audience::of(member)));
        }
        Ok(vec![self.record_step()])
    }

    pub(super) fn command_battle(
        &mut self,
        command: DungeonMasterCommand,
    ) -> Result<Vec<TableChange>, TableProblem> {
        let removed_combatant_id: Option<CombatantID> = match &command {
            DungeonMasterCommand::RemoveCombatant { combatant_id } => Some(*combatant_id),
            _ => None,
        };
        if let Err(violation) = self.battle.submit_dungeon_master_command(command) {
            return Err(self.explain(&violation, Audience::DungeonMaster));
        }

        let mut changes: Vec<TableChange> = vec![self.record_step()];
        if let Some(removed_combatant_id) = removed_combatant_id {
            let subject: ClaimSubject = ClaimSubject::Combatant {
                combatant_id: removed_combatant_id,
            };
            self.settings
                .claim_requests
                .retain(|claim_request: &ClaimRequest| claim_request.subject != subject);
            changes.push(TableChange::SettingsChanged);
        }
        Ok(changes)
    }

    pub(super) fn start_battle(&mut self) -> Result<Vec<TableChange>, TableProblem> {
        if let Err(violation) = self.battle.start() {
            return Err(self.explain(&violation, Audience::DungeonMaster));
        }
        Ok(vec![self.record_step()])
    }

    pub(super) fn restart_battle(
        &mut self,
        are_combatants_kept: bool,
    ) -> Result<Vec<TableChange>, TableProblem> {
        let previous_battle: Battle = std::mem::replace(
            &mut self.battle,
            RoomTable::create_battle(self.room.edition, &self.settings),
        );
        self.battle_log = BattleLog::new(rand::random());
        let mut previous_records: BTreeMap<CombatantID, CombatantRecord> =
            std::mem::take(&mut self.settings.records_by_combatant_id);
        self.settings.claim_requests.clear();

        let mut changes: Vec<TableChange> = vec![TableChange::BattleReplaced];
        if are_combatants_kept {
            for combatant in previous_battle.combatants() {
                if combatant.has_left() {
                    continue;
                }
                let added_combatant_id: CombatantID = match self.battle.add_combatant(
                    combatant.side_id(),
                    combatant.stat_block().clone(),
                    combatant.position(),
                ) {
                    Ok(added_combatant_id) => added_combatant_id,
                    Err(violation) => {
                        return Err(self.explain(&violation, Audience::DungeonMaster));
                    }
                };
                if let Some(record) = previous_records.remove(&combatant.id()) {
                    self.settings
                        .records_by_combatant_id
                        .insert(added_combatant_id, record);
                }
            }
            changes.push(self.record_step());
        }
        changes.push(TableChange::SettingsChanged);
        Ok(changes)
    }

    pub(super) fn rewind(&mut self, step_count: u32) -> Result<Vec<TableChange>, TableProblem> {
        let last_step_number: u32 = self.battle_log.last_step_number();
        if step_count == 0 || last_step_number == 0 {
            return Err(TableProblem::NothingToUndo);
        }

        let event_count: usize = self
            .battle_log
            .length_after_step(last_step_number.saturating_sub(step_count));
        self.rebuild_battle(event_count);
        self.battle_log.shorten(rand::random(), event_count);
        self.settings
            .records_by_combatant_id
            .retain(|combatant_id: &CombatantID, _| self.battle.combatant(*combatant_id).is_some());
        self.settings
            .claim_requests
            .retain(|claim_request: &ClaimRequest| match claim_request.subject {
                ClaimSubject::Combatant { combatant_id } => {
                    self.battle.combatant(combatant_id).is_some()
                }
                ClaimSubject::Character { .. } => true,
            });
        self.settings.is_automatic_play_paused = self.has_automatic_combatant();
        Ok(vec![
            TableChange::BattleRewound { event_count },
            TableChange::SettingsChanged,
        ])
    }

    pub(super) fn find_monster(&self, monster_id: &str) -> Result<LoadedCreature, TableProblem> {
        let library: &ContentLibrary = self.compendium.library(self.room.edition);
        let monster: &MonsterDefinition =
            library
                .find_monster(monster_id)
                .ok_or_else(|| TableProblem::UnknownMonster {
                    monster_id: monster_id.to_string(),
                })?;
        Ok(LoadedCreature {
            edition: self.room.edition,
            stat_block: monster.create_stat_block(library),
            features: CombatantFeature::of_monster(monster),
        })
    }

    pub(super) fn add_copies(
        &mut self,
        loaded_creature: LoadedCreature,
        count: u32,
        side_id: SideID,
        position: Option<Position>,
        controller: CombatantController,
        is_concealed: bool,
    ) -> Result<Vec<TableChange>, TableProblem> {
        if count == 0 || count > RoomTable::MAXIMUM_MONSTERS_AT_ONCE {
            return Err(TableProblem::WrongCount {
                maximum_count: RoomTable::MAXIMUM_MONSTERS_AT_ONCE,
            });
        }

        let mut stat_blocks: Vec<StatBlock> = Vec::new();
        for _ in 0..count {
            stat_blocks.push(loaded_creature.stat_block.clone());
        }
        let record: CombatantRecord = CombatantRecord {
            controller,
            is_concealed,
            features: loaded_creature.features,
        };
        self.add_stat_blocks(stat_blocks, side_id, position, record)
    }

    pub(super) fn add_creature(
        &mut self,
        loaded_creature: Option<LoadedCreature>,
        side_id: SideID,
        position: Option<Position>,
        controller: CombatantController,
    ) -> Result<Vec<TableChange>, TableProblem> {
        let loaded_creature: LoadedCreature = self.require_loaded(loaded_creature)?;
        let record: CombatantRecord = CombatantRecord {
            controller,
            is_concealed: false,
            features: loaded_creature.features,
        };
        self.add_stat_blocks(vec![loaded_creature.stat_block], side_id, position, record)
    }

    pub(super) fn require_loaded(
        &self,
        loaded_creature: Option<LoadedCreature>,
    ) -> Result<LoadedCreature, TableProblem> {
        let loaded_creature: LoadedCreature =
            loaded_creature.ok_or(TableProblem::UnknownCreature)?;
        if loaded_creature.edition != self.room.edition {
            return Err(TableProblem::WrongEdition {
                name: loaded_creature.stat_block.name,
                needed_edition: loaded_creature.edition.to_string(),
                room_edition: self.room.edition.to_string(),
            });
        }
        Ok(loaded_creature)
    }

    pub(super) fn set_controller(
        &mut self,
        combatant_id: CombatantID,
        controller: CombatantController,
    ) -> Result<Vec<TableChange>, TableProblem> {
        self.require_combatant(combatant_id)?;
        if let CombatantController::Player { user_id } = controller
            && !self
                .member(user_id)
                .is_some_and(|member: &RoomMember| member.role == RoomRole::Player)
        {
            return Err(TableProblem::ControllerNotAPlayer);
        }
        self.settings.record_mut(combatant_id).controller = controller;
        Ok(vec![TableChange::SettingsChanged])
    }

    pub(super) fn set_battlefield(
        &mut self,
        battlefield: BattlefieldSettings,
    ) -> Result<Vec<TableChange>, TableProblem> {
        battlefield.check()?;
        self.require_nothing_pending()?;
        self.settings.battlefield = battlefield;
        self.rebuild_battle(self.battle.event_log().len());
        if let BattlePhase::Ended { .. } = self.battle.phase() {
            return Ok(vec![TableChange::SettingsChanged]);
        }

        let mut placed_combatants: Vec<(CombatantID, CreatureSize, Position)> = Vec::new();
        for combatant in self.battle.combatants() {
            if !combatant.has_left() {
                placed_combatants.push((
                    combatant.id(),
                    combatant.stat_block().size,
                    combatant.position(),
                ));
            }
        }
        for (combatant_id, size, position) in placed_combatants {
            if self
                .battle
                .is_space_free(size.space_at(position), Some(combatant_id))
            {
                continue;
            }
            let free_positions: Vec<Position> = FreeSpaceFinder::new(&self.battle, &self.settings)
                .find_near(position, Some(combatant_id), &[size]);
            if let Some(free_position) = free_positions.first()
                && let Err(violation) = self.battle.submit_dungeon_master_command(
                    DungeonMasterCommand::PlaceCombatant {
                        combatant_id,
                        position: *free_position,
                    },
                )
            {
                return Err(self.explain(&violation, Audience::DungeonMaster));
            }
        }
        let mut changes: Vec<TableChange> = vec![TableChange::SettingsChanged];
        if self.battle.event_log().len() > self.battle_log.entries().len() {
            changes.push(self.record_step());
        }
        Ok(changes)
    }

    fn add_stat_blocks(
        &mut self,
        stat_blocks: Vec<StatBlock>,
        side_id: SideID,
        position: Option<Position>,
        record: CombatantRecord,
    ) -> Result<Vec<TableChange>, TableProblem> {
        self.require_nothing_pending()?;
        if let BattlePhase::Ended { .. } = self.battle.phase() {
            return Err(TableProblem::RuleBroken {
                message: RuleViolation::BattleIsOver.to_string(),
            });
        }
        if self.battle.combatants().len() + stat_blocks.len() > RoomTable::MAXIMUM_COMBATANTS {
            return Err(TableProblem::TooManyCombatants {
                maximum_count: RoomTable::MAXIMUM_COMBATANTS,
            });
        }
        let mut sizes: Vec<CreatureSize> = Vec::new();
        for stat_block in &stat_blocks {
            sizes.push(stat_block.size);
        }
        let free_space_finder: FreeSpaceFinder<'_> =
            FreeSpaceFinder::new(&self.battle, &self.settings);
        let positions: Vec<Position> = match position {
            Some(position) => free_space_finder.find_near(position, None, &sizes),
            None => free_space_finder.find_starting_spots(side_id, &sizes),
        };
        if positions.len() < stat_blocks.len() {
            return Err(TableProblem::NoFreeSpace);
        }

        let is_group: bool = stat_blocks.len() > 1;
        for (mut stat_block, position) in stat_blocks.into_iter().zip(positions) {
            stat_block.name = self.unused_name(&stat_block.name, is_group);
            match self.battle.add_combatant(side_id, stat_block, position) {
                Ok(combatant_id) => {
                    self.settings
                        .records_by_combatant_id
                        .insert(combatant_id, record.clone());
                }
                Err(violation) => return Err(self.explain(&violation, Audience::DungeonMaster)),
            }
        }
        Ok(vec![TableChange::SettingsChanged, self.record_step()])
    }

    fn unused_name(&self, base_name: &str, is_group: bool) -> String {
        let mut number: u32 = 1;
        let mut name: String = if is_group {
            format!("{base_name} {number}")
        } else {
            base_name.to_string()
        };
        while self.is_name_used(&name) {
            number += 1;
            name = format!("{base_name} {number}");
        }
        name
    }

    fn is_name_used(&self, name: &str) -> bool {
        for combatant in self.battle.combatants() {
            if combatant.name() == name {
                return true;
            }
        }
        false
    }

    fn has_automatic_combatant(&self) -> bool {
        for record in self.settings.records_by_combatant_id.values() {
            if record.controller == CombatantController::Automatic {
                return true;
            }
        }
        false
    }

    fn require_nothing_pending(&self) -> Result<(), TableProblem> {
        let is_reaction_pending: bool = self.battle.interrupted_action().is_some()
            || self.battle.interrupted_move().is_some()
            || self.battle.triggered_combatant_id().is_some();
        if is_reaction_pending {
            return Err(TableProblem::ReactionPending);
        }
        Ok(())
    }
}
