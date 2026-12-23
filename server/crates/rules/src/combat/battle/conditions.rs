use crate::combat::{Battle, BattleEvent, RuleViolation};
use crate::combatants::{Combatant, CombatantID, LifeState, SavingThrowThreat};
use crate::conditions::{
    ActiveCondition, Condition, ConditionDuration, ConditionEnding, Exhaustion,
};
use crate::effects::{EffectEndTrigger, EffectSource};
use crate::rulesets::Ruleset;

impl Battle {
    pub(super) fn resolve_apply_condition(
        &mut self,
        combatant_id: CombatantID,
        condition: Condition,
    ) -> Result<(), RuleViolation> {
        let combatant: &Combatant = self.require_living_target(combatant_id)?;
        if combatant.conditions().has(condition) {
            return Err(RuleViolation::AlreadyHasCondition {
                combatant_id,
                condition,
            });
        }
        if combatant.is_immune_to(condition) || condition.caused_by() == Some(combatant_id) {
            return Err(RuleViolation::ImmuneToCondition {
                combatant_id,
                condition,
            });
        }
        if let Some(cause_id) = condition.caused_by() {
            self.state.roster().require(cause_id)?;
        }

        let (duration, source_id): (ConditionDuration, CombatantID) = match condition {
            Condition::Grappled { grappler_id } => (
                ConditionDuration::UntilEscaped {
                    difficulty_class: None,
                },
                grappler_id,
            ),
            _ => (ConditionDuration::UntilRemoved, combatant_id),
        };
        self.apply_condition(combatant_id, condition, &duration, source_id);
        self.settle_consequences();
        Ok(())
    }

    pub(super) fn resolve_remove_condition(
        &mut self,
        combatant_id: CombatantID,
        condition: Condition,
    ) -> Result<(), RuleViolation> {
        let combatant: &Combatant = self.require_living_target(combatant_id)?;
        if !combatant.conditions().has(condition) {
            return Err(RuleViolation::DoesNotHaveCondition {
                combatant_id,
                condition,
            });
        }
        if condition == Condition::Unconscious && combatant.is_down() {
            return Err(RuleViolation::StillAtZeroHitPoints { combatant_id });
        }

        self.end_condition_and_its_effects(combatant_id, condition);
        self.settle_consequences();
        Ok(())
    }

    pub(super) fn end_condition_and_its_effects(
        &mut self,
        combatant_id: CombatantID,
        condition: Condition,
    ) {
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        let effect_sources: Vec<EffectSource> = combatant.conditions().effect_sources_of(condition);
        let has_apart_from_effects: bool = combatant.conditions().has_apart_from_effects(condition);
        for effect_source in effect_sources {
            self.end_effect_on(combatant_id, effect_source);
        }
        if has_apart_from_effects {
            self.end_condition(combatant_id, condition);
        }
    }

    pub(super) fn end_condition(&mut self, combatant_id: CombatantID, condition: Condition) {
        let is_kept_up_by_an_effect: bool = !self.state.roster()[combatant_id]
            .conditions()
            .effect_sources_of(condition)
            .is_empty();
        self.record(BattleEvent::ConditionRemoved {
            combatant_id,
            condition,
            is_kept_up_by_an_effect,
        });
        if let Condition::Grappled { grappler_id } = condition {
            self.end_conditions_held_by_the_grapple_of(combatant_id, grappler_id);
            self.end_effects_of_source_when(
                combatant_id,
                grappler_id,
                EffectEndTrigger::GrappleBySourceEnds,
            );
        }
    }

    fn end_conditions_held_by_the_grapple_of(
        &mut self,
        combatant_id: CombatantID,
        grappler_id: CombatantID,
    ) {
        let active_conditions: Vec<ActiveCondition> = self.state.roster()[combatant_id]
            .conditions()
            .all()
            .to_vec();
        for active_condition in active_conditions {
            if active_condition.ending().grappler_id() == Some(grappler_id) {
                self.end_condition(combatant_id, active_condition.condition());
            }
        }
    }

    //TODO: A speed change during a turn should change the movement left in that turn
    pub(super) fn resolve_set_exhaustion_level(
        &mut self,
        combatant_id: CombatantID,
        exhaustion_level: u32,
    ) -> Result<(), RuleViolation> {
        if exhaustion_level > Exhaustion::DEADLY_LEVEL {
            return Err(RuleViolation::ExhaustionLevelTooHigh { exhaustion_level });
        }
        let combatant: &Combatant = self.require_living_target(combatant_id)?;
        if combatant.stat_block().is_immune_to_exhaustion {
            return Err(RuleViolation::ImmuneToExhaustion { combatant_id });
        }
        let exhaustion: Exhaustion = Exhaustion::new(exhaustion_level);
        let maximum_hit_points_before: u32 = combatant.hit_points().maximum();
        let current_hit_points: u32 = combatant.hit_points().current();
        let maximum_hit_points_after: u32 =
            self.state.ruleset().maximum_hit_points_after_exhaustion(
                combatant.stat_block().maximum_hit_points,
                exhaustion,
            );

        self.record(BattleEvent::ExhaustionLevelChanged {
            combatant_id,
            exhaustion_level,
        });
        if maximum_hit_points_after != maximum_hit_points_before {
            self.record(BattleEvent::MaximumHitPointsChanged {
                combatant_id,
                maximum_hit_points: maximum_hit_points_after,
                remaining_hit_points: current_hit_points.min(maximum_hit_points_after),
            });
        }
        if exhaustion.is_deadly() {
            self.change_life_state(combatant_id, LifeState::Dead);
        }
        self.settle_consequences();
        Ok(())
    }

    pub(super) fn resolve_reveal_combatant(
        &mut self,
        combatant_id: CombatantID,
    ) -> Result<(), RuleViolation> {
        let combatant: &Combatant = self.state.roster().require(combatant_id)?;
        if combatant.hiding_stealth_total().is_none() {
            return Err(RuleViolation::NotHiding { combatant_id });
        }

        self.record(BattleEvent::HidingEnded { combatant_id });
        Ok(())
    }

    pub(super) fn resolve_set_field_of_view_hiding(&mut self, is_enabled: bool) {
        self.record(BattleEvent::FieldOfViewHidingChanged { is_enabled });
        self.reveal_the_hidden_in_view();
    }

    pub(super) fn reveal_the_hidden_in_view(&mut self) {
        if !self.state.is_field_of_view_hiding_enabled() {
            return;
        }

        let mut revealed_combatant_ids: Vec<CombatantID> = Vec::new();
        for combatant in self.state.roster().combatants() {
            if combatant.hiding_stealth_total().is_some()
                && self.state.enemy_with_a_view_of(combatant.id()).is_some()
            {
                revealed_combatant_ids.push(combatant.id());
            }
        }

        for combatant_id in revealed_combatant_ids {
            self.record(BattleEvent::HidingEnded { combatant_id });
        }
    }

    //TODO: A longer duration should replace a shorter one
    pub(super) fn apply_condition(
        &mut self,
        combatant_id: CombatantID,
        condition: Condition,
        duration: &ConditionDuration,
        source_id: CombatantID,
    ) {
        if self.state.roster()[combatant_id]
            .conditions()
            .has_apart_from_effects(condition)
        {
            return;
        }

        if condition == Condition::Prone && self.state.is_move_interrupted(combatant_id) {
            self.record(BattleEvent::MoveStopped { combatant_id });
        }
        let round_of_next_turn: u32 = self.state.turn_tracker().round_of_next_turn(combatant_id);
        self.record(BattleEvent::ConditionApplied {
            combatant_id,
            condition,
            ending: duration.ending_from(
                round_of_next_turn,
                source_id,
                self.escape_difficulty_class(source_id, condition),
            ),
        });
        if condition == Condition::Unconscious {
            self.apply_condition(
                combatant_id,
                Condition::Prone,
                &ConditionDuration::UntilRemoved,
                source_id,
            );
        }
    }

    pub(super) fn end_conditions_after_turn_of(&mut self, combatant_id: CombatantID) {
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        if combatant.life_state() == LifeState::Dead {
            return;
        }

        let round: u32 = self.state.turn_tracker().round();
        let active_conditions: Vec<ActiveCondition> = combatant.conditions().all().to_vec();
        for active_condition in active_conditions {
            let ending: &ConditionEnding = active_condition.ending();
            let mut is_over: bool = ending.is_over_after_turn_in(round);
            if !is_over && let Some(saving_throw) = ending.repeated_saving_throw() {
                let threat: SavingThrowThreat = SavingThrowThreat {
                    is_magical: false,
                    conditions: vec![active_condition.condition().kind()],
                };
                is_over = self.roll_saving_throw(combatant_id, saving_throw, &threat);
            }
            if is_over {
                self.end_condition(combatant_id, active_condition.condition());
            }
        }
    }

    pub(super) fn release_grapples_of_the_incapacitated(&mut self) {
        for (combatant_id, grappler_id) in self.grapples() {
            if !self.state.roster()[grappler_id].can_act() {
                self.end_condition(combatant_id, Condition::Grappled { grappler_id });
            }
        }
    }

    pub(super) fn release_grapples_out_of_reach_after_moving(&mut self, moved_id: CombatantID) {
        for (combatant_id, grappler_id) in self.grapples() {
            let is_out_of_reach: bool = self.state.distance_between(grappler_id, combatant_id)
                > self.state.roster()[grappler_id].longest_reach_in_feet();
            if (combatant_id == moved_id || grappler_id == moved_id) && is_out_of_reach {
                self.end_condition(combatant_id, Condition::Grappled { grappler_id });
            }
        }
    }

    fn grapples(&self) -> Vec<(CombatantID, CombatantID)> {
        let mut grapples: Vec<(CombatantID, CombatantID)> = Vec::new();
        for combatant in self.state.roster().combatants() {
            for active_condition in combatant.conditions().all() {
                if let Condition::Grappled { grappler_id } = active_condition.condition() {
                    grapples.push((combatant.id(), grappler_id));
                }
            }
        }
        grapples
    }

    pub(super) fn end_lost_dodges(&mut self) {
        let ruleset: &dyn Ruleset = self.state.ruleset();
        let mut combatant_ids_that_lost_their_dodge: Vec<CombatantID> = Vec::new();
        for combatant in self.state.roster().combatants() {
            if combatant.is_dodging() && !(combatant.can_act() && combatant.can_move(ruleset)) {
                combatant_ids_that_lost_their_dodge.push(combatant.id());
            }
        }

        for combatant_id in combatant_ids_that_lost_their_dodge {
            self.record(BattleEvent::DodgeEnded { combatant_id });
        }
    }

    fn require_living_target(
        &self,
        combatant_id: CombatantID,
    ) -> Result<&Combatant, RuleViolation> {
        let combatant: &Combatant = self.state.roster().require(combatant_id)?;
        if combatant.life_state() == LifeState::Dead {
            return Err(RuleViolation::TargetIsDead {
                target_id: combatant_id,
            });
        }
        Ok(combatant)
    }
}
