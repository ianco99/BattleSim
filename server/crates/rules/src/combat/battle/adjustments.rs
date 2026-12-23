use crate::combat::{Battle, BattleEvent, RuleViolation};
use crate::combatants::{Combatant, CombatantAdjustment, CombatantID, LifeState};
use crate::conditions::{ActiveCondition, Condition};
use crate::effects::EffectSource;

impl Battle {
    const LOWEST_HIT_POINTS_ALIVE: u32 = 1;
    const LONGEST_NAME: usize = 60;

    pub(super) fn resolve_adjust_combatant(
        &mut self,
        combatant_id: CombatantID,
        adjustment: CombatantAdjustment,
    ) -> Result<(), RuleViolation> {
        self.require_present(combatant_id)?;
        self.check_adjustment(combatant_id, &adjustment)?;

        self.record(BattleEvent::CombatantAdjusted {
            combatant_id,
            adjustment: adjustment.clone(),
        });
        match adjustment {
            CombatantAdjustment::HitPoints { .. } => {
                self.fit_life_state_to_hit_points(combatant_id);
            }
            CombatantAdjustment::Size { .. } => self.update_areas_quietly(),
            _ => {}
        }
        self.settle_consequences();
        Ok(())
    }

    fn check_adjustment(
        &self,
        combatant_id: CombatantID,
        adjustment: &CombatantAdjustment,
    ) -> Result<(), RuleViolation> {
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        if adjustment.is_about_the_turn()
            && self
                .state
                .turn_tracker()
                .find_active_turn(combatant_id)
                .is_none()
        {
            return Err(RuleViolation::NotThisCombatantsTurn { combatant_id });
        }

        match adjustment {
            CombatantAdjustment::MaximumHitPoints { maximum: 0 } => {
                Err(RuleViolation::NoMaximumHitPoints)
            }
            CombatantAdjustment::Name { name }
                if name.trim().is_empty() || name.chars().count() > Battle::LONGEST_NAME =>
            {
                Err(RuleViolation::UnusableName {
                    longest_name: Battle::LONGEST_NAME,
                })
            }
            CombatantAdjustment::Size { size } => {
                self.state
                    .battlefield()
                    .check_space(size.space_at(combatant.position()))?;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn fit_life_state_to_hit_points(&mut self, combatant_id: CombatantID) {
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        let life_state: LifeState = if !combatant.hit_points().is_at_zero() {
            LifeState::Alive
        } else if combatant.is_down() {
            combatant.life_state()
        } else {
            combatant.life_state_at_zero_hit_points()
        };
        self.change_life_state(combatant_id, life_state);
    }

    pub(super) fn resolve_set_life_state(
        &mut self,
        combatant_id: CombatantID,
        life_state: LifeState,
    ) -> Result<(), RuleViolation> {
        let combatant: &Combatant = self.require_present(combatant_id)?;
        let current_hit_points: u32 = if life_state.is_down() {
            0
        } else {
            combatant
                .hit_points()
                .current()
                .max(Battle::LOWEST_HIT_POINTS_ALIVE)
        };
        if combatant.hit_points().current() != current_hit_points {
            self.record(BattleEvent::CombatantAdjusted {
                combatant_id,
                adjustment: CombatantAdjustment::HitPoints {
                    current: current_hit_points,
                },
            });
        }
        self.change_life_state(combatant_id, life_state);
        self.settle_consequences();
        Ok(())
    }

    pub(super) fn resolve_restore_combatant(
        &mut self,
        combatant_id: CombatantID,
    ) -> Result<(), RuleViolation> {
        self.require_present(combatant_id)?;

        self.end_concentration(combatant_id);
        self.end_every_effect_on(combatant_id);
        self.record(BattleEvent::CombatantRestored { combatant_id });
        self.end_every_condition_of(combatant_id);
        self.settle_consequences();
        Ok(())
    }

    pub(super) fn end_every_effect_on(&mut self, combatant_id: CombatantID) {
        let mut sources: Vec<EffectSource> = Vec::new();
        for active_effect in self.state.roster()[combatant_id].active_effects().all() {
            if !sources.contains(&active_effect.source()) {
                sources.push(active_effect.source());
            }
        }
        for source in sources {
            self.end_effect_on(combatant_id, source);
        }
    }

    fn end_every_condition_of(&mut self, combatant_id: CombatantID) {
        let active_conditions: Vec<ActiveCondition> = self.state.roster()[combatant_id]
            .conditions()
            .all()
            .to_vec();
        for active_condition in active_conditions {
            let condition: Condition = active_condition.condition();
            if self.state.roster()[combatant_id]
                .conditions()
                .has_apart_from_effects(condition)
            {
                self.end_condition(combatant_id, condition);
            }
        }
    }

    pub(super) fn require_present(
        &self,
        combatant_id: CombatantID,
    ) -> Result<&Combatant, RuleViolation> {
        let combatant: &Combatant = self.state.roster().require(combatant_id)?;
        if combatant.has_left() {
            return Err(RuleViolation::UnknownCombatant { combatant_id });
        }
        Ok(combatant)
    }
}
