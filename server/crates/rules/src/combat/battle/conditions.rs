use crate::combat::{Battle, BattleEvent, RuleViolation};
use crate::combatants::{Combatant, CombatantID, LifeState};
use crate::conditions::{Condition, Exhaustion};
use crate::ruleset::Ruleset;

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
        if combatant.conditions().is_immune_to(condition)
            || condition.caused_by() == Some(combatant_id)
        {
            return Err(RuleViolation::ImmuneToCondition {
                combatant_id,
                condition,
            });
        }
        if let Some(cause_id) = condition.caused_by() {
            self.state.roster().require(cause_id)?;
        }

        self.apply_condition(combatant_id, condition);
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

        self.record(BattleEvent::ConditionRemoved {
            combatant_id,
            condition,
        });
        self.settle_consequences();
        Ok(())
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
        let exhaustion: Exhaustion = Exhaustion::new(exhaustion_level);
        let maximum_hit_points_before: u32 = combatant.hit_points().maximum();
        let current_hit_points: u32 = combatant.hit_points().current();
        let maximum_hit_points_after: u32 = exhaustion.reduced_maximum_hit_points(
            combatant.stat_block().maximum_hit_points,
            self.state.ruleset(),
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

    pub(super) fn apply_condition(&mut self, combatant_id: CombatantID, condition: Condition) {
        if self.state.roster()[combatant_id]
            .conditions()
            .has(condition)
        {
            return;
        }

        if condition == Condition::Prone && self.state.is_move_interrupted(combatant_id) {
            self.record(BattleEvent::MoveStopped { combatant_id });
        }
        self.record(BattleEvent::ConditionApplied {
            combatant_id,
            condition,
        });
        if condition == Condition::Unconscious {
            self.apply_condition(combatant_id, Condition::Prone);
        }
    }

    pub(super) fn release_grapples_of_the_incapacitated(&mut self) {
        let mut released_grapples: Vec<(CombatantID, Condition)> = Vec::new();
        for combatant in self.state.roster().combatants() {
            for condition in combatant.conditions().all() {
                if let Condition::Grappled { grappler_id } = condition
                    && !self.state.roster()[*grappler_id].can_act()
                {
                    released_grapples.push((combatant.id(), *condition));
                }
            }
        }

        for (combatant_id, condition) in released_grapples {
            self.record(BattleEvent::ConditionRemoved {
                combatant_id,
                condition,
            });
        }
    }

    pub(super) fn end_lost_dodges(&mut self) {
        let ruleset: Ruleset = self.state.ruleset();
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
