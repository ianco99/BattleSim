use std::collections::{BTreeMap, BTreeSet};

use crate::combat::{CombatantRoster, RuleViolation, TurnSlot, TurnState};
use crate::combatants::CombatantID;

pub struct TurnTracker {
    initiative_totals_by_combatant_id: BTreeMap<CombatantID, i64>,
    turn_order: Vec<TurnSlot>,
    current_slot_index: usize,
    round: u32,
    active_turns: Vec<TurnState>,
    free_turn: Option<TurnState>,
    combatants_with_a_turn_this_round: BTreeSet<CombatantID>,
}

impl TurnTracker {
    pub const FIRST_ROUND: u32 = 1;
    pub const FIRST_SLOT_INDEX: usize = 0;

    pub fn new() -> TurnTracker {
        TurnTracker {
            initiative_totals_by_combatant_id: BTreeMap::new(),
            turn_order: Vec::new(),
            current_slot_index: TurnTracker::FIRST_SLOT_INDEX,
            round: 0,
            active_turns: Vec::new(),
            free_turn: None,
            combatants_with_a_turn_this_round: BTreeSet::new(),
        }
    }

    pub fn initiative_total(&self, combatant_id: CombatantID) -> Option<i64> {
        self.initiative_totals_by_combatant_id
            .get(&combatant_id)
            .copied()
    }

    pub fn highest_initiative_total_in(&self, turn_slot: &TurnSlot) -> Option<i64> {
        let mut highest_initiative_total: Option<i64> = None;
        for combatant_id in turn_slot.combatant_ids() {
            highest_initiative_total =
                highest_initiative_total.max(self.initiative_total(*combatant_id));
        }
        highest_initiative_total
    }

    pub fn turn_order(&self) -> &[TurnSlot] {
        &self.turn_order
    }

    pub fn current_slot_index(&self) -> usize {
        self.current_slot_index
    }

    pub fn round(&self) -> u32 {
        self.round
    }

    pub fn active_turns(&self) -> &[TurnState] {
        &self.active_turns
    }

    pub fn slot_index_of(&self, combatant_id: CombatantID) -> Option<usize> {
        self.turn_order
            .iter()
            .position(|turn_slot: &TurnSlot| turn_slot.contains(combatant_id))
    }

    pub fn is_acting_freely(&self, combatant_id: CombatantID) -> bool {
        match &self.free_turn {
            Some(free_turn) => free_turn.combatant_id() == combatant_id,
            None => false,
        }
    }

    pub fn find_active_turn(&self, combatant_id: CombatantID) -> Option<&TurnState> {
        self.free_turn
            .iter()
            .chain(self.active_turns.iter())
            .find(|active_turn: &&TurnState| active_turn.combatant_id() == combatant_id)
    }

    pub fn find_active_turn_mut(&mut self, combatant_id: CombatantID) -> Option<&mut TurnState> {
        self.free_turn
            .iter_mut()
            .chain(self.active_turns.iter_mut())
            .find(|active_turn: &&mut TurnState| active_turn.combatant_id() == combatant_id)
    }

    pub fn round_of_next_turn(&self, combatant_id: CombatantID) -> u32 {
        if self
            .combatants_with_a_turn_this_round
            .contains(&combatant_id)
        {
            return self.round + 1;
        }
        self.round
    }

    pub fn check_turn_order(
        turn_order: &[TurnSlot],
        roster: &CombatantRoster,
    ) -> Result<(), RuleViolation> {
        let mut listed_combatant_ids: BTreeSet<CombatantID> = BTreeSet::new();
        for turn_slot in turn_order {
            if turn_slot.combatant_ids().is_empty() {
                return Err(RuleViolation::TurnOrderHasEmptySlot);
            }

            for combatant_id in turn_slot.combatant_ids() {
                roster.require(*combatant_id)?;
                if !listed_combatant_ids.insert(*combatant_id) {
                    return Err(RuleViolation::TurnOrderRepeatsCombatant {
                        combatant_id: *combatant_id,
                    });
                }
            }
        }

        for combatant_id in roster.combatant_ids() {
            if !listed_combatant_ids.contains(&combatant_id) {
                return Err(RuleViolation::TurnOrderMissesCombatant { combatant_id });
            }
        }

        Ok(())
    }

    pub fn active_slot_index_in(&self, turn_order: &[TurnSlot]) -> usize {
        let mut active_slot_index: usize = TurnTracker::FIRST_SLOT_INDEX;
        if let Some(active_turn) = self.active_turns.first() {
            for (slot_index, turn_slot) in turn_order.iter().enumerate() {
                if turn_slot.contains(active_turn.combatant_id()) {
                    active_slot_index = slot_index;
                }
            }
        }
        active_slot_index
    }

    pub fn combatants_ready_to_join_slot(&self, turn_slot: &TurnSlot) -> Vec<CombatantID> {
        let mut combatant_ids_ready_to_join: Vec<CombatantID> = Vec::new();
        for combatant_id in turn_slot.combatant_ids() {
            let has_turn_now: bool = self.find_active_turn(*combatant_id).is_some();
            let has_had_turn_this_round: bool = self
                .combatants_with_a_turn_this_round
                .contains(combatant_id);
            if !has_turn_now && !has_had_turn_this_round {
                combatant_ids_ready_to_join.push(*combatant_id);
            }
        }
        combatant_ids_ready_to_join
    }

    pub fn set_initiative_total(&mut self, combatant_id: CombatantID, initiative_total: i64) {
        self.initiative_totals_by_combatant_id
            .insert(combatant_id, initiative_total);
    }

    pub fn set_turn_order(&mut self, turn_order: Vec<TurnSlot>, current_slot_index: usize) {
        self.turn_order = turn_order;
        self.current_slot_index = current_slot_index;
    }

    pub fn start_round(&mut self, round: u32) {
        self.round = round;
        self.combatants_with_a_turn_this_round.clear();
    }

    pub fn start_slot(&mut self, slot_index: usize) {
        self.current_slot_index = slot_index;
    }

    pub fn start_turn(&mut self, combatant_id: CombatantID, movement_in_feet: u32) {
        self.active_turns
            .push(TurnState::new(combatant_id, movement_in_feet));
        self.combatants_with_a_turn_this_round.insert(combatant_id);
    }

    pub fn end_turn(&mut self, combatant_id: CombatantID) {
        self.active_turns
            .retain(|active_turn: &TurnState| active_turn.combatant_id() != combatant_id);
    }

    pub fn start_free_turn(&mut self, combatant_id: CombatantID) {
        self.free_turn = Some(TurnState::without_limits(combatant_id));
    }

    pub fn end_free_turn(&mut self) {
        self.free_turn = None;
    }
}
