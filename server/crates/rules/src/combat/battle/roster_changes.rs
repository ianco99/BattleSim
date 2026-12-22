use crate::battlefields::Position;
use crate::combat::{
    Battle, BattleEvent, BattlePhase, InitiativeEntry, RuleViolation, TurnSlot, TurnTracker,
};
use crate::combatants::{Combatant, CombatantID, SideID, StatBlock};
use crate::dice::{AdvantageState, D20Roll};
use crate::rulesets::Ruleset;

impl Battle {
    pub fn add_combatant(
        &mut self,
        side_id: SideID,
        stat_block: StatBlock,
        position: Position,
    ) -> Result<CombatantID, RuleViolation> {
        if let BattlePhase::Ended { .. } = self.state.phase() {
            return Err(RuleViolation::BattleIsOver);
        }

        self.state
            .check_space_is_free(stat_block.size.space_at(position), None)?;

        let combatant_id: CombatantID = self.state.roster().next_combatant_id();
        self.record(BattleEvent::CombatantJoined {
            combatant_id,
            side_id,
            stat_block: Box::new(stat_block),
            position,
        });
        if self.state.is_in_progress() {
            let initiative_entry: InitiativeEntry = self.roll_initiative_for(combatant_id);
            self.join_turn_order(initiative_entry);
        }
        Ok(combatant_id)
    }

    pub(super) fn roll_initiative_for(&mut self, combatant_id: CombatantID) -> InitiativeEntry {
        let ruleset: &dyn Ruleset = self.state.ruleset();
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        let initiative_bonus: i64 =
            combatant.initiative_bonus() - i64::from(combatant.d20_penalty(ruleset));
        let advantage_state: AdvantageState = combatant.initiative_advantage_state(ruleset);
        let initiative_roll: D20Roll = self.roll_d20_for(combatant_id, advantage_state);
        let initiative_total: i64 = i64::from(initiative_roll.kept_die_result()) + initiative_bonus;
        self.record(BattleEvent::InitiativeRolled {
            combatant_id,
            initiative_roll,
            initiative_bonus,
            initiative_total,
        });
        InitiativeEntry {
            combatant_id,
            total: initiative_total,
            initiative_bonus,
        }
    }

    pub(super) fn resolve_remove_combatant(
        &mut self,
        combatant_id: CombatantID,
    ) -> Result<(), RuleViolation> {
        let combatant: &Combatant = self.state.roster().require(combatant_id)?;
        if combatant.has_left() {
            return Err(RuleViolation::UnknownCombatant { combatant_id });
        }
        self.state.require_no_awaited_reaction()?;

        self.record(BattleEvent::CombatantLeft { combatant_id });
        if self.state.phase() == BattlePhase::Setup {
            return Ok(());
        }

        self.settle_consequences();
        if self.state.is_in_progress() {
            self.leave_turn_order(combatant_id);
        }
        Ok(())
    }

    pub(super) fn resolve_end_battle(&mut self) -> Result<(), RuleViolation> {
        self.state.require_in_progress()?;
        self.record(BattleEvent::BattleEnded {
            winning_side_id: None,
        });
        Ok(())
    }

    fn join_turn_order(&mut self, initiative_entry: InitiativeEntry) {
        let turn_tracker: &TurnTracker = self.state.turn_tracker();
        let mut turn_order: Vec<TurnSlot> = turn_tracker.turn_order().to_vec();
        let mut joining_slot_index: usize = turn_order.len();
        for (slot_index, turn_slot) in turn_order.iter().enumerate().rev() {
            if turn_tracker.highest_initiative_total_in(turn_slot) >= Some(initiative_entry.total) {
                break;
            }
            joining_slot_index = slot_index;
        }
        turn_order.insert(
            joining_slot_index,
            TurnSlot::single(initiative_entry.combatant_id),
        );

        let mut current_slot_index: usize = turn_tracker.current_slot_index();
        if joining_slot_index <= current_slot_index {
            current_slot_index += 1;
        }
        self.record(BattleEvent::TurnOrderSet {
            turn_order,
            current_slot_index,
        });
    }

    fn leave_turn_order(&mut self, combatant_id: CombatantID) {
        let turn_tracker: &TurnTracker = self.state.turn_tracker();
        let mut turn_order: Vec<TurnSlot> = Vec::new();
        let mut current_slot_index: usize = turn_tracker.current_slot_index();
        for (slot_index, turn_slot) in turn_tracker.turn_order().iter().enumerate() {
            let remaining_slot: TurnSlot = turn_slot.without(combatant_id);
            if !remaining_slot.combatant_ids().is_empty() {
                turn_order.push(remaining_slot);
            } else if slot_index < turn_tracker.current_slot_index() {
                current_slot_index -= 1;
            }
        }
        self.record(BattleEvent::TurnOrderSet {
            turn_order,
            current_slot_index,
        });
    }
}
