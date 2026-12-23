use serde::{Deserialize, Serialize};

use crate::combatants::{AbilityCheck, CombatantID, SavingThrow};
use crate::conditions::{Condition, ConditionKind};
use crate::effects::{
    Effect, EffectEndTrigger, EffectEnding, EffectSource, LastingEffect, LastingEffectGroup,
};
use crate::spells::RepeatableSpell;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveEffect {
    source: EffectSource,
    effect_id: String,
    effects: Vec<LastingEffect>,
    repeated_saving_throw: Option<SavingThrow>,
    effects_of_failing_again: Vec<Effect>,
    escape_check: Option<AbilityCheck>,
    end_triggers: Vec<EffectEndTrigger>,
    ending: EffectEnding,
}

impl ActiveEffect {
    pub(crate) fn new(
        source: EffectSource,
        lasting_effect_group: &LastingEffectGroup,
        effects: Vec<LastingEffect>,
        ending: EffectEnding,
    ) -> ActiveEffect {
        ActiveEffect {
            source,
            effect_id: lasting_effect_group.effect_id.clone(),
            effects,
            repeated_saving_throw: lasting_effect_group.repeated_saving_throw,
            effects_of_failing_again: lasting_effect_group.effects_of_failing_again.clone(),
            escape_check: lasting_effect_group.escape_check,
            end_triggers: lasting_effect_group.end_triggers.clone(),
            ending,
        }
    }

    pub fn source(&self) -> EffectSource {
        self.source
    }

    pub fn effect_id(&self) -> &str {
        &self.effect_id
    }

    pub fn effects(&self) -> &[LastingEffect] {
        &self.effects
    }

    pub fn repeated_saving_throw(&self) -> Option<SavingThrow> {
        self.repeated_saving_throw
    }

    pub fn effects_of_failing_again(&self) -> &[Effect] {
        &self.effects_of_failing_again
    }

    pub fn escape_check(&self) -> Option<AbilityCheck> {
        self.escape_check
    }

    pub fn ending(&self) -> EffectEnding {
        self.ending
    }

    pub fn ends_when(&self, end_trigger: EffectEndTrigger) -> bool {
        self.end_triggers.contains(&end_trigger)
    }

    pub fn repeatable_spell(&self) -> Option<&RepeatableSpell> {
        for effect in &self.effects {
            if let LastingEffect::CanRepeatSpell { repeatable_spell } = effect {
                return Some(repeatable_spell);
            }
        }
        None
    }

    pub(crate) fn remember_targets(&mut self, target_ids: &[CombatantID]) {
        for effect in &mut self.effects {
            if let LastingEffect::CanRepeatSpell { repeatable_spell } = effect {
                repeatable_spell.last_target_ids = target_ids.to_vec();
            }
        }
    }

    pub fn imposed_conditions(&self) -> Vec<Condition> {
        let mut imposed_conditions: Vec<Condition> = Vec::new();
        for condition_kind in self.imposed_condition_kinds() {
            imposed_conditions.push(Condition::from_kind(
                condition_kind,
                self.source.combatant_id,
            ));
        }
        imposed_conditions
    }

    pub fn imposed_condition_kinds(&self) -> Vec<ConditionKind> {
        LastingEffect::imposed_condition_kinds(&self.effects)
    }
}
