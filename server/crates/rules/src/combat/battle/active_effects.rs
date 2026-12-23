use crate::combat::{Battle, BattleEvent, RuleViolation};
use crate::combatants::{Combatant, CombatantID, LifeState, SavingThrow, SavingThrowThreat};
use crate::conditions::{Condition, ConditionDuration};
use crate::effects::{
    ActiveEffect, EffectContext, EffectEndTrigger, EffectEnding, EffectSource, LastingEffect,
    LastingEffectGroup, RollModifier, RollPurpose, TurnMoment,
};

impl Battle {
    pub(super) fn start_effects_on(
        &mut self,
        target_id: CombatantID,
        source: EffectSource,
        lasting_effect_group: &LastingEffectGroup,
    ) {
        let round_of_next_turn: u32 = self
            .state
            .turn_tracker()
            .round_of_next_turn(source.combatant_id);
        let ending: EffectEnding = match lasting_effect_group
            .duration
            .ending_from(round_of_next_turn)
        {
            Some(ending) => ending,
            None => return,
        };
        if ending == EffectEnding::WithConcentration && !self.is_concentrating_on(source) {
            return;
        }
        self.start_effects_with_ending(target_id, source, lasting_effect_group, ending);
    }

    pub(super) fn start_effects_with_ending(
        &mut self,
        target_id: CombatantID,
        source: EffectSource,
        lasting_effect_group: &LastingEffectGroup,
        ending: EffectEnding,
    ) {
        let effects: Vec<LastingEffect> =
            self.effects_not_prevented(target_id, source, &lasting_effect_group.effects);
        if effects.is_empty() {
            return;
        }

        self.record(BattleEvent::ActiveEffectStarted {
            target_id,
            active_effect: ActiveEffect::new(source, lasting_effect_group, effects, ending),
        });
        if self.state.roster()[target_id]
            .conditions()
            .has(Condition::Unconscious)
        {
            self.apply_condition(
                target_id,
                Condition::Prone,
                &ConditionDuration::UntilRemoved,
                source.combatant_id,
            );
        }
    }

    fn effects_not_prevented(
        &mut self,
        target_id: CombatantID,
        source: EffectSource,
        effects: &[LastingEffect],
    ) -> Vec<LastingEffect> {
        let mut effects_not_prevented: Vec<LastingEffect> = Vec::new();
        for effect in effects {
            if let LastingEffect::ImposeCondition { condition } = effect {
                let condition: Condition = Condition::from_kind(*condition, source.combatant_id);
                if self.state.roster()[target_id].is_immune_to(condition) {
                    self.record(BattleEvent::ConditionPrevented {
                        combatant_id: target_id,
                        condition,
                    });
                    continue;
                }
            }
            effects_not_prevented.push(effect.clone());
        }
        effects_not_prevented
    }

    pub(super) fn end_effect_on(&mut self, target_id: CombatantID, source: EffectSource) {
        self.record(BattleEvent::ActiveEffectEnded { target_id, source });
    }

    pub(super) fn resolve_end_effect(
        &mut self,
        combatant_id: CombatantID,
        source: EffectSource,
    ) -> Result<(), RuleViolation> {
        let combatant: &Combatant = self.state.roster().require(combatant_id)?;
        let mut is_under_effect: bool = false;
        for active_effect in combatant.active_effects().all() {
            is_under_effect = is_under_effect || active_effect.source() == source;
        }
        if !is_under_effect {
            return Err(RuleViolation::NotUnderEffect { combatant_id });
        }

        self.end_effect_on(combatant_id, source);
        self.settle_consequences();
        Ok(())
    }

    pub(super) fn end_effects_when(
        &mut self,
        target_id: CombatantID,
        end_trigger: EffectEndTrigger,
    ) {
        let sources: Vec<EffectSource> = self.state.roster()[target_id]
            .active_effects()
            .sources_ending_when(end_trigger);
        for source in sources {
            self.end_effect_on(target_id, source);
        }
    }

    pub(super) fn end_effects_of_source_when(
        &mut self,
        target_id: CombatantID,
        source_id: CombatantID,
        end_trigger: EffectEndTrigger,
    ) {
        let sources: Vec<EffectSource> = self.state.roster()[target_id]
            .active_effects()
            .sources_ending_when(end_trigger);
        for source in sources {
            if source.combatant_id == source_id {
                self.end_effect_on(target_id, source);
            }
        }
    }

    pub(super) fn apply_effects_each_turn(
        &mut self,
        combatant_id: CombatantID,
        moment: TurnMoment,
    ) {
        let first_new_event_index: usize = self.event_log.len();
        for (source, effects) in self.state.roster()[combatant_id]
            .active_effects()
            .effects_each_turn_at(moment)
        {
            if self.state.roster()[combatant_id].life_state() != LifeState::Dead {
                self.apply_effects(&effects, EffectContext::from_source(source, combatant_id));
            }
        }
        self.test_concentration_after_damage_since(first_new_event_index);
    }

    pub(super) fn end_effects_running_out_at(
        &mut self,
        combatant_id: CombatantID,
        moment: TurnMoment,
    ) {
        let round: u32 = self.state.turn_tracker().round();
        let mut finished_effects: Vec<(CombatantID, EffectSource)> = Vec::new();
        for combatant in self.state.roster().combatants() {
            for active_effect in combatant.active_effects().all() {
                if active_effect.source().combatant_id == combatant_id
                    && active_effect.ending().is_over_at(moment, round)
                {
                    finished_effects.push((combatant.id(), active_effect.source()));
                }
            }
        }

        for (target_id, source) in finished_effects {
            self.end_effect_on(target_id, source);
        }
        self.end_areas_running_out_at(combatant_id, moment);
    }

    pub(super) fn end_effects_on_the_dead(&mut self) {
        let mut finished_effects: Vec<(CombatantID, EffectSource)> = Vec::new();
        for combatant in self.state.roster().combatants() {
            if combatant.life_state() == LifeState::Dead {
                for active_effect in combatant.active_effects().all() {
                    finished_effects.push((combatant.id(), active_effect.source()));
                }
            }
        }

        for (target_id, source) in finished_effects {
            self.end_effect_on(target_id, source);
        }
    }

    pub(super) fn repeat_saving_throws_against_effects(&mut self, combatant_id: CombatantID) {
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        if combatant.life_state() == LifeState::Dead {
            return;
        }

        let active_effects: Vec<ActiveEffect> = combatant.active_effects().all().to_vec();
        for active_effect in active_effects {
            let saving_throw: SavingThrow = match active_effect.repeated_saving_throw() {
                Some(saving_throw) => saving_throw,
                None => continue,
            };
            let source: EffectSource = active_effect.source();
            let threat: SavingThrowThreat = SavingThrowThreat {
                is_magical: source.is_magical(),
                conditions: active_effect.imposed_condition_kinds(),
            };
            if self.roll_saving_throw(combatant_id, saving_throw, &threat) {
                self.end_effect_on(combatant_id, source);
            } else if !active_effect.effects_of_failing_again().is_empty() {
                self.end_effect_on(combatant_id, source);
                self.apply_effects(
                    active_effect.effects_of_failing_again(),
                    EffectContext::from_source(source, combatant_id),
                );
            }
        }
    }

    pub(super) fn roll_modifiers_for(
        &mut self,
        combatant_id: CombatantID,
        roll_purpose: RollPurpose,
    ) -> Vec<RollModifier> {
        let mut roll_modifiers: Vec<RollModifier> = Vec::new();
        for (source, effect) in self.state.roster()[combatant_id]
            .active_effects()
            .effects_that_count()
        {
            match (effect, roll_purpose) {
                (LastingEffect::RollBonus { dice }, _)
                | (LastingEffect::AttackRollBonus { dice }, RollPurpose::Attack)
                | (LastingEffect::SavingThrowBonus { dice }, RollPurpose::SavingThrow) => {
                    roll_modifiers.push(RollModifier::bonus(source, self.dice_roller.roll(*dice)));
                }
                (LastingEffect::RollPenalty { dice }, _) => {
                    roll_modifiers
                        .push(RollModifier::penalty(source, self.dice_roller.roll(*dice)));
                }
                _ => {}
            }
        }
        roll_modifiers
    }
}
