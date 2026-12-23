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
        self.state
            .check_space_is_free(stat_block.size.space_at(position), None)?;

        let combatant_id: CombatantID = self.state.roster().next_combatant_id();
        self.record(BattleEvent::CombatantJoined {
            combatant_id,
            side_id,
            stat_block: Box::new(stat_block),
            position,
        });
        if self.state.phase() != BattlePhase::Setup {
            let initiative_entry: InitiativeEntry = self.roll_initiative_for(combatant_id);
            self.join_turn_order(initiative_entry);
            self.start_turn_if_no_one_acts(combatant_id);
        }
        Ok(combatant_id)
    }

    pub fn add_away_combatant(
        &mut self,
        side_id: SideID,
        stat_block: StatBlock,
        position: Position,
    ) -> CombatantID {
        let combatant_id: CombatantID = self.state.roster().next_combatant_id();
        self.record(BattleEvent::CombatantJoined {
            combatant_id,
            side_id,
            stat_block: Box::new(stat_block),
            position,
        });
        self.record(BattleEvent::CombatantSentAway { combatant_id });
        combatant_id
    }

    pub fn leave_the_away_behind(&mut self) {
        let mut away_combatant_ids: Vec<CombatantID> = Vec::new();
        for combatant in self.state.roster().away_combatants() {
            away_combatant_ids.push(combatant.id());
        }
        for combatant_id in away_combatant_ids {
            self.record(BattleEvent::CombatantLeft { combatant_id });
        }
        if !self.state.is_ending_automatic() {
            self.record(BattleEvent::AutomaticEndingChanged { is_enabled: true });
        }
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
        if self.state.roster().find_away(combatant_id).is_some() {
            self.record(BattleEvent::CombatantLeft { combatant_id });
            self.settle_consequences();
            return Ok(());
        }
        self.require_present(combatant_id)?;
        self.state.require_no_awaited_reaction()?;

        if self.state.phase() == BattlePhase::Setup {
            self.cut_ties_of(combatant_id);
            self.record(BattleEvent::CombatantLeft { combatant_id });
            return Ok(());
        }

        self.record(BattleEvent::CombatantLeft { combatant_id });
        self.settle_consequences();
        self.leave_turn_order(combatant_id);
        Ok(())
    }

    pub(super) fn resolve_end_battle(&mut self) -> Result<(), RuleViolation> {
        self.state.require_in_progress()?;
        self.record(BattleEvent::BattleEnded {
            winning_side_id: None,
        });
        Ok(())
    }

    pub(super) fn resolve_resume_battle(&mut self) -> Result<(), RuleViolation> {
        match self.state.phase() {
            BattlePhase::Setup => return Err(RuleViolation::BattleNotStarted),
            BattlePhase::InProgress => return Err(RuleViolation::BattleAlreadyStarted),
            BattlePhase::Ended { .. } => {}
        }

        let is_one_side_left: bool =
            self.state.roster().sides_still_standing().len() < Battle::MINIMUM_SIDES;
        if is_one_side_left && self.state.is_ending_automatic() {
            self.record(BattleEvent::AutomaticEndingChanged { is_enabled: false });
        }
        self.record(BattleEvent::BattleResumed);
        self.settle_consequences();
        if self.state.is_in_progress() && self.state.turn_tracker().active_turns().is_empty() {
            self.advance_to_next_turn_slot();
        }
        Ok(())
    }

    pub(super) fn resolve_set_automatic_ending(&mut self, is_enabled: bool) {
        if self.state.is_ending_automatic() != is_enabled {
            self.record(BattleEvent::AutomaticEndingChanged { is_enabled });
        }
        self.settle_consequences();
    }

    pub(super) fn join_turn_order(&mut self, initiative_entry: InitiativeEntry) {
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
        if joining_slot_index <= current_slot_index && !turn_tracker.turn_order().is_empty() {
            current_slot_index += 1;
        }
        self.record(BattleEvent::TurnOrderSet {
            turn_order,
            current_slot_index,
        });
    }

    pub(super) fn start_turn_if_no_one_acts(&mut self, combatant_id: CombatantID) {
        let turn_tracker: &TurnTracker = self.state.turn_tracker();
        if !self.state.is_in_progress() || !turn_tracker.active_turns().is_empty() {
            return;
        }
        if let Some(slot_index) = turn_tracker.slot_index_of(combatant_id) {
            self.advance_to_turn_slot(slot_index);
        }
    }

    pub(super) fn leave_turn_order(&mut self, combatant_id: CombatantID) {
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
