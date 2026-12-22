use serde::Deserialize;

use crate::attacks::DamageType;
use crate::combatants::{Combatant, SavingThrow};
use crate::conditions::{ConditionDuration, ConditionKind};
use crate::dice::DiceExpression;
use crate::effects::{EffectContext, EffectRequirement};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Effect {
    Damage {
        dice: DiceExpression,
        damage_type: DamageType,
    },
    ApplyCondition {
        condition: ConditionKind,
        duration: ConditionDuration,
    },
    RequireSavingThrow {
        saving_throw: SavingThrow,
        failure_effects: Vec<Effect>,
        is_damage_halved_on_success: bool,
    },
    OnlyIf {
        requirement: EffectRequirement,
        effects: Vec<Effect>,
    },
}

impl Effect {
    pub fn applicable_among<'effects>(
        effects: &'effects [Effect],
        target: &Combatant,
        context: EffectContext,
    ) -> Vec<&'effects Effect> {
        let mut applicable_effects: Vec<&'effects Effect> = Vec::new();
        for effect in effects {
            match effect {
                Effect::OnlyIf {
                    requirement,
                    effects,
                } => {
                    if requirement.is_met(target, context) {
                        applicable_effects
                            .extend(Effect::applicable_among(effects, target, context));
                    }
                }
                _ => applicable_effects.push(effect),
            }
        }
        applicable_effects
    }
}
