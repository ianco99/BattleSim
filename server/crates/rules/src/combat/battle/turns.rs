use std::collections::BTreeSet;

use crate::areas::AreaMoment;
use crate::combat::{Battle, BattleEvent, RuleViolation, TurnTracker};
use crate::combatants::{Combatant, CombatantID, LifeState, SideID};
use crate::effects::TurnMoment;

impl Battle {
    pub(super) fn resolve_end_turn(
        &mut self,
        combatant_id: CombatantID,
    ) -> Result<(), RuleViolation> {
        self.state.require_turn_of(combatant_id)?;

        self.end_turn(combatant_id);
        self.settle_deaths();
        if self.state.is_in_progress() && self.state.turn_tracker().active_turns().is_empty() {
            self.advance_to_next_turn_slot();
        }
        Ok(())
    }

    pub(super) fn settle_consequences(&mut self) {
        if self.state.interrupted_action().is_none() {
            self.settle_areas();
        }
        self.trigger_death_bursts();
        self.end_effects_on_the_dead();
        self.end_repeats_without_targets();
        self.end_lost_concentrations();
        self.release_grapples_of_the_incapacitated();
        self.end_lost_dodges();
        self.reveal_the_hidden_in_view();
        if !self.state.is_in_progress() {
            return;
        }

        self.end_battle_if_one_side_remains();
        if !self.state.is_in_progress() {
            return;
        }

        if self.state.interrupted_action().is_some() {
            self.settle_interrupted_action();
            return;
        }

        self.withdraw_lost_trigger();
        self.settle_interrupted_move();
        if !self.state.is_in_progress() {
            return;
        }

        let mut downed_combatant_ids: Vec<CombatantID> = Vec::new();
        for active_turn in self.state.turn_tracker().active_turns() {
            if self.state.roster()[active_turn.combatant_id()].is_down() {
                downed_combatant_ids.push(active_turn.combatant_id());
            }
        }

        if downed_combatant_ids.is_empty() {
            return;
        }

        for combatant_id in downed_combatant_ids {
            self.end_turn(combatant_id);
        }

        if self.state.turn_tracker().active_turns().is_empty() {
            self.advance_to_next_turn_slot();
        }
    }

    fn settle_deaths(&mut self) {
        self.settle_areas();
        self.trigger_death_bursts();
        self.end_effects_on_the_dead();
        self.end_repeats_without_targets();
        self.end_lost_concentrations();
        if self.state.is_in_progress() {
            self.end_battle_if_one_side_remains();
        }
    }

    fn end_turn(&mut self, combatant_id: CombatantID) {
        self.apply_effects_each_turn(combatant_id, TurnMoment::End);
        self.apply_areas_during_turn(combatant_id, AreaMoment::TurnEnds);
        self.end_conditions_after_turn_of(combatant_id);
        self.repeat_saving_throws_against_effects(combatant_id);
        self.end_effects_running_out_at(combatant_id, TurnMoment::End);
        self.end_lost_concentrations();
        self.reveal_the_hidden_in_view();
        self.record(BattleEvent::TurnEnded { combatant_id });
    }

    fn end_battle_if_one_side_remains(&mut self) {
        if !self.state.is_ending_automatic() {
            return;
        }

        let sides_still_standing: BTreeSet<SideID> =
            self.state.roster().sides_still_standing_anywhere();
        if sides_still_standing.len() >= Battle::MINIMUM_SIDES {
            return;
        }

        let winning_side_id: Option<SideID> = sides_still_standing.first().copied();
        self.record(BattleEvent::BattleEnded { winning_side_id });
    }

    pub(super) fn advance_to_next_turn_slot(&mut self) {
        self.advance_to_turn_slot(self.state.turn_tracker().current_slot_index() + 1);
    }

    pub(super) fn advance_to_turn_slot(&mut self, slot_index: usize) {
        let slot_count: usize = self.state.turn_tracker().turn_order().len();
        if slot_count == 0 {
            return;
        }

        let mut next_slot_index: usize = slot_index;
        for _ in 0..=slot_count {
            if next_slot_index >= slot_count {
                next_slot_index = TurnTracker::FIRST_SLOT_INDEX;
                self.record(BattleEvent::RoundStarted {
                    round: self.state.turn_tracker().round() + 1,
                });
            }

            self.begin_turn_slot(next_slot_index);
            self.settle_deaths();
            if !self.state.turn_tracker().active_turns().is_empty() || !self.state.is_in_progress()
            {
                return;
            }
            next_slot_index = self.state.turn_tracker().current_slot_index() + 1;
        }
    }

    pub(super) fn resolve_start_turn_of(
        &mut self,
        combatant_id: CombatantID,
    ) -> Result<(), RuleViolation> {
        self.state.require_in_progress()?;
        let combatant: &Combatant = self.require_present(combatant_id)?;
        if combatant.life_state() == LifeState::Dead {
            return Err(RuleViolation::TargetIsDead {
                target_id: combatant_id,
            });
        }
        self.state.require_no_awaited_reaction()?;
        let slot_index: usize = match self.state.turn_tracker().slot_index_of(combatant_id) {
            Some(slot_index) => slot_index,
            None => return Err(RuleViolation::TurnOrderMissesCombatant { combatant_id }),
        };

        let mut acting_combatant_ids: Vec<CombatantID> = Vec::new();
        for active_turn in self.state.turn_tracker().active_turns() {
            acting_combatant_ids.push(active_turn.combatant_id());
        }
        for acting_combatant_id in acting_combatant_ids {
            self.end_turn(acting_combatant_id);
        }
        self.settle_deaths();
        if self.state.is_in_progress() {
            self.advance_to_turn_slot(slot_index);
        }
        Ok(())
    }

    pub(super) fn begin_turn_slot(&mut self, slot_index: usize) {
        let combatant_ids: Vec<CombatantID> = self.state.turn_tracker().turn_order()[slot_index]
            .combatant_ids()
            .to_vec();
        self.record(BattleEvent::TurnSlotStarted {
            slot_index,
            combatant_ids: combatant_ids.clone(),
        });

        for combatant_id in combatant_ids {
            self.begin_turn(combatant_id);
        }
    }

    pub(super) fn begin_turn(&mut self, combatant_id: CombatantID) {
        let combatant: &Combatant = match self.state.roster().find(combatant_id) {
            Some(combatant) => combatant,
            None => return,
        };
        let life_state: LifeState = combatant.life_state();
        let movement_in_feet: u32 = combatant.movement_per_turn_in_feet(self.state.ruleset());

        self.end_effects_lasting_until_the_turn_of(combatant_id);
        self.end_effects_running_out_at(combatant_id, TurnMoment::Start);
        self.end_concentration_that_ran_out(combatant_id);
        self.end_lost_concentrations();
        self.reveal_the_hidden_in_view();

        match life_state {
            LifeState::Alive => {
                self.record(BattleEvent::TurnStarted {
                    combatant_id,
                    movement_in_feet,
                });
                self.regain_resources_of_the_turn(combatant_id);
                self.roll_recharges(combatant_id);
                self.regenerate(combatant_id);
                self.apply_effects_each_turn(combatant_id, TurnMoment::Start);
                self.apply_auras_as_turn_starts(combatant_id);
                self.drift_areas_of(combatant_id);
                self.apply_areas_during_turn(combatant_id, AreaMoment::TurnStarts);
                if self.state.roster()[combatant_id].is_down() {
                    self.end_turn(combatant_id);
                }
            }
            LifeState::Dying { .. } => {
                self.record(BattleEvent::TurnStarted {
                    combatant_id,
                    movement_in_feet,
                });
                self.resolve_death_saving_throw(combatant_id);
                self.apply_areas_during_turn(combatant_id, AreaMoment::TurnStarts);
                if self.state.roster()[combatant_id].is_down() {
                    self.end_turn(combatant_id);
                }
            }
            LifeState::Stable | LifeState::Dead => {
                self.end_effects_running_out_at(combatant_id, TurnMoment::End);
            }
        }
    }

    fn end_effects_lasting_until_the_turn_of(&mut self, combatant_id: CombatantID) {
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        let mut events: Vec<BattleEvent> = Vec::new();
        if combatant.has_used_reaction() && combatant.life_state() != LifeState::Dead {
            events.push(BattleEvent::ReactionRegained { combatant_id });
        }
        if combatant.is_dodging() {
            events.push(BattleEvent::DodgeEnded { combatant_id });
        }
        if combatant.help_target_id().is_some() {
            events.push(BattleEvent::HelpExpired { combatant_id });
        }
        if combatant.readied_action().is_some() {
            events.push(BattleEvent::ReadiedActionExpired { combatant_id });
        }

        for event in events {
            self.record(event);
        }
    }
}
