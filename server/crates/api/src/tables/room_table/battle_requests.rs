use std::collections::BTreeMap;

use content::ContentLibrary;
use content::monsters::MonsterDefinition;
use rules::battlefields::Position;
use rules::combat::{Battle, BattleEvent, DungeonMasterCommand, Intent, RuleViolation};
use rules::combatants::{CombatantID, CreatureSize, SideID, StatBlock};

use crate::rooms::{RoomMember, RoomRole};
use crate::tables::{
    Audience, BattleLog, BattlefieldSettings, CombatantController, CombatantFeature,
    CombatantRecord, FreeSpaceFinder, LoadedCreature, RoomTable, TableChange, TableProblem,
    TableSettings,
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
        if !member.is_dungeon_master() {
            self.require_open_curtain()?;
        }
        let settings: &TableSettings = &self.settings;
        let result: Result<Vec<BattleEvent>, RuleViolation> = match intent {
            Intent::EndTurn { combatant_id } => self.automatic_player.end_turn(
                &mut self.battle,
                combatant_id,
                &|combatant_id: CombatantID| settings.is_playing_automatically(combatant_id),
            ),
            _ => self.battle.submit(intent),
        };
        if let Err(violation) = result {
            return Err(self.explain(&violation, Audience::of(member)));
        }
        Ok(vec![self.record_step(false)])
    }

    pub(super) fn command_battle(
        &mut self,
        command: DungeonMasterCommand,
    ) -> Result<Vec<TableChange>, TableProblem> {
        self.command_battle_together(vec![command], false)
    }

    pub(super) fn start_battle(&mut self) -> Result<Vec<TableChange>, TableProblem> {
        if let Err(violation) = self.battle.start() {
            return Err(self.explain(&violation, Audience::DungeonMaster));
        }
        Ok(vec![self.record_step(false)])
    }

    pub fn replace_unreadable_battle(&mut self) -> Result<Vec<TableChange>, TableProblem> {
        self.is_saved_battle_unreadable = true;
        self.restart_battle(false)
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
        let mut waiting_ids_by_previous_id: BTreeMap<CombatantID, CombatantID> = BTreeMap::new();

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
            for combatant in previous_battle.away_combatants() {
                let added_combatant_id: CombatantID = self.battle.add_away_combatant(
                    combatant.side_id(),
                    combatant.stat_block().clone(),
                    combatant.position(),
                );
                if let Some(record) = previous_records.remove(&combatant.id()) {
                    self.settings
                        .records_by_combatant_id
                        .insert(added_combatant_id, record);
                }
                waiting_ids_by_previous_id.insert(combatant.id(), added_combatant_id);
            }
            if !previous_battle.is_ending_automatic() {
                self.command(DungeonMasterCommand::SetAutomaticEnding { is_enabled: false })?;
            }
            if self.battle.event_log().is_empty() {
                changes.push(TableChange::SettingsChanged);
                return Ok(changes);
            }
            changes.push(self.record_step(false));
        }
        self.replace_waiting(&waiting_ids_by_previous_id);
        changes.push(TableChange::ScenesReplaced);
        changes.push(TableChange::SettingsChanged);
        Ok(changes)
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
        RoomTable::check_copy_count(count)?;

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
                .battlefield()
                .check_space(size.space_at(position))
                .is_ok()
            {
                continue;
            }
            let free_positions: Vec<Position> = FreeSpaceFinder::new(&self.battle, &self.settings)
                .find_near(position, &[combatant_id], &[size]);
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
            changes.push(self.record_step(false));
        }
        Ok(changes)
    }

    pub(super) fn add_stat_blocks(
        &mut self,
        stat_blocks: Vec<StatBlock>,
        side_id: SideID,
        position: Option<Position>,
        record: CombatantRecord,
    ) -> Result<Vec<TableChange>, TableProblem> {
        self.require_nothing_pending()?;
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
            Some(position) => free_space_finder.find_near(position, &[], &sizes),
            None => free_space_finder.find_starting_spots(side_id, &[], &sizes),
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
        Ok(vec![TableChange::SettingsChanged, self.record_step(false)])
    }

    pub(super) fn check_copy_count(count: u32) -> Result<(), TableProblem> {
        if count == 0 || count > RoomTable::MAXIMUM_MONSTERS_AT_ONCE {
            return Err(TableProblem::WrongCount {
                maximum_count: RoomTable::MAXIMUM_MONSTERS_AT_ONCE,
            });
        }
        Ok(())
    }

    fn unused_name(&self, base_name: &str, is_group: bool) -> String {
        let mut number: u32 = 1;
        let mut name: String = if is_group || self.is_numbered(base_name) {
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

    fn is_numbered(&self, base_name: &str) -> bool {
        for combatant in self
            .battle
            .combatants()
            .chain(self.battle.away_combatants())
        {
            let name: &str = combatant.name();
            if name != base_name
                && RoomTable::name_without_number(name) == base_name
                && !combatant.has_left()
            {
                return true;
            }
        }
        false
    }

    fn is_name_used(&self, name: &str) -> bool {
        for combatant in self
            .battle
            .combatants()
            .chain(self.battle.away_combatants())
        {
            if combatant.name() == name && !combatant.has_left() {
                return true;
            }
        }
        false
    }

    pub(super) fn require_nothing_pending(&self) -> Result<(), TableProblem> {
        let is_reaction_pending: bool = self.battle.interrupted_action().is_some()
            || self.battle.interrupted_move().is_some()
            || self.battle.triggered_combatant_id().is_some();
        if is_reaction_pending {
            return Err(TableProblem::ReactionPending);
        }
        Ok(())
    }
}
