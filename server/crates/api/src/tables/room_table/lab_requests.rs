use rules::battlefields::Position;
use rules::combat::{BattlePhase, DungeonMasterCommand};
use rules::combatants::{Combatant, CombatantID, SideID, StatBlock};
use rules::dice::DiceExpression;

use crate::rooms::{RoomMember, RoomRole};
use crate::tables::{
    Audience, CombatantController, CombatantRecord, Pointer, RoomTable, SharedPointer, TableChange,
    TableProblem,
};

impl RoomTable {
    const MAXIMUM_COMMANDS_AT_ONCE: usize = 200;
    const LONGEST_ROLL_LABEL: usize = 60;

    pub(super) fn command_battle_together(
        &mut self,
        commands: Vec<DungeonMasterCommand>,
        is_secret: bool,
    ) -> Result<Vec<TableChange>, TableProblem> {
        if commands.is_empty() || commands.len() > RoomTable::MAXIMUM_COMMANDS_AT_ONCE {
            return Err(TableProblem::WrongCommandCount {
                maximum_count: RoomTable::MAXIMUM_COMMANDS_AT_ONCE,
            });
        }

        let event_count: usize = self.battle.event_log().len();
        for command in commands {
            self.command(command)?;
        }
        if self.battle.event_log().len() == event_count {
            return Ok(Vec::new());
        }
        let step_recorded: TableChange = self.record_step(is_secret);
        let mut changes: Vec<TableChange> = vec![step_recorded, TableChange::SettingsChanged];
        if self.forget_missing_combatants() {
            changes.push(TableChange::ScenesReplaced);
        }
        Ok(changes)
    }

    pub(super) fn roll_dice(
        &mut self,
        member: &RoomMember,
        label: &str,
        dice: DiceExpression,
        is_secret: bool,
    ) -> Result<Vec<TableChange>, TableProblem> {
        if member.role == RoomRole::Spectator {
            return Err(TableProblem::OnlyPlayer);
        }
        if is_secret && !member.is_dungeon_master() {
            return Err(TableProblem::OnlyDungeonMaster);
        }
        let trimmed_label: &str = label.trim();
        if trimmed_label.chars().count() > RoomTable::LONGEST_ROLL_LABEL {
            return Err(TableProblem::LabelTooLong {
                longest_label: RoomTable::LONGEST_ROLL_LABEL,
            });
        }

        let full_label: String = if trimmed_label.is_empty() {
            format!("{} rolls", member.username)
        } else {
            format!("{} rolls for {trimmed_label}:", member.username)
        };
        self.command(DungeonMasterCommand::RollDice {
            label: full_label,
            dice,
        })?;
        Ok(vec![self.record_step(is_secret)])
    }

    pub(super) fn move_token(
        &mut self,
        member: &RoomMember,
        combatant_id: CombatantID,
        position: Position,
    ) -> Result<Vec<TableChange>, TableProblem> {
        self.require_control(member, combatant_id)?;
        if !member.is_dungeon_master() {
            self.require_open_curtain()?;
            if self.battle.phase() == BattlePhase::InProgress
                || !self.settings.can_players_move_freely
            {
                return Err(TableProblem::TokenBoundToTurn);
            }
            let combatant: &Combatant = self
                .battle
                .combatant(combatant_id)
                .ok_or(TableProblem::UnknownCombatant)?;
            if !self
                .battle
                .is_space_free(combatant.space_at(position), &[combatant_id])
            {
                return Err(TableProblem::SpaceTaken);
            }
        }
        self.command(DungeonMasterCommand::PlaceCombatant {
            combatant_id,
            position,
        })?;
        Ok(vec![self.record_step(false)])
    }

    pub(super) fn duplicate_combatant(
        &mut self,
        combatant_id: CombatantID,
        count: u32,
    ) -> Result<Vec<TableChange>, TableProblem> {
        self.require_combatant(combatant_id)?;
        RoomTable::check_copy_count(count)?;
        let combatant: &Combatant = self
            .battle
            .combatant(combatant_id)
            .ok_or(TableProblem::UnknownCombatant)?;
        let side_id: SideID = combatant.side_id();
        let position: Position = combatant.position();
        let mut stat_block: StatBlock = combatant.stat_block().clone();
        stat_block.name = RoomTable::name_without_number(&stat_block.name).to_string();
        let mut record: CombatantRecord =
            match self.settings.records_by_combatant_id.get(&combatant_id) {
                Some(record) => record.clone(),
                None => CombatantRecord::default(),
            };
        if record.controller.is_player() {
            record.controller = CombatantController::DungeonMaster;
        }

        let mut stat_blocks: Vec<StatBlock> = Vec::new();
        for _ in 0..count {
            stat_blocks.push(stat_block.clone());
        }
        self.add_stat_blocks(stat_blocks, side_id, Some(position), record)
    }

    pub(super) fn name_without_number(name: &str) -> &str {
        match name.rsplit_once(' ') {
            Some((base_name, number)) if number.parse::<u32>().is_ok() => base_name,
            _ => name,
        }
    }

    pub fn share_pointer(&self, member: &RoomMember, pointer: Pointer) -> Option<SharedPointer> {
        let is_hidden_from_players: bool =
            self.settings.is_curtain_drawn && Audience::of(member) == Audience::Players;
        if member.role == RoomRole::Spectator || is_hidden_from_players || !pointer.is_valid() {
            return None;
        }
        Some(SharedPointer {
            user_id: member.user_id,
            username: member.username.clone(),
            pointer,
        })
    }

    pub(super) fn require_open_curtain(&self) -> Result<(), TableProblem> {
        if self.settings.is_curtain_drawn {
            return Err(TableProblem::CurtainDrawn);
        }
        Ok(())
    }
}
