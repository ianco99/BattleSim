use serde::Deserialize;

use crate::attacks::DamageType;
use crate::combatants::{Combatant, SavingThrow};
use crate::conditions::{ConditionDuration, ConditionKind};
use crate::dice::{DiceExpression, DiceRoll, DiceRoller};
use crate::effects::{EffectContext, EffectRequirement};
use crate::spells::{LastingEffect, LastingSpell};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Effect {
    Damage {
        dice: DiceExpression,
        damage_type: DamageType,
    },
    #[serde(skip)]
    RolledDamage {
        damage_roll: DiceRoll,
        damage_type: DamageType,
    },
    Heal {
        dice: DiceExpression,
    },
    ApplyCondition {
        condition: ConditionKind,
        duration: ConditionDuration,
    },
    #[serde(skip)]
    StartSpell {
        lasting_spell: LastingSpell,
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

    pub fn is_any_harmful(effects: &[Effect]) -> bool {
        for effect in effects {
            let is_harmful: bool = match effect {
                Effect::Heal { .. } => false,
                Effect::OnlyIf { effects, .. } => Effect::is_any_harmful(effects),
                Effect::StartSpell { lasting_spell } => {
                    LastingEffect::is_any_harmful(&lasting_spell.effects)
                }
                Effect::Damage { .. }
                | Effect::RolledDamage { .. }
                | Effect::ApplyCondition { .. }
                | Effect::RequireSavingThrow { .. } => true,
            };
            if is_harmful {
                return true;
            }
        }
        false
    }

    pub fn strengthened(
        effects: &[Effect],
        additional_dice: u32,
        additional_amount: i64,
    ) -> Vec<Effect> {
        let mut strengthened_effects: Vec<Effect> = Vec::new();
        for effect in effects {
            strengthened_effects.push(match effect {
                Effect::Damage { dice, damage_type } => Effect::Damage {
                    dice: dice.strengthened(additional_dice, additional_amount),
                    damage_type: *damage_type,
                },
                Effect::Heal { dice } => Effect::Heal {
                    dice: dice.strengthened(additional_dice, additional_amount),
                },
                Effect::RequireSavingThrow {
                    saving_throw,
                    failure_effects,
                    is_damage_halved_on_success,
                } => Effect::RequireSavingThrow {
                    saving_throw: *saving_throw,
                    failure_effects: Effect::strengthened(
                        failure_effects,
                        additional_dice,
                        additional_amount,
                    ),
                    is_damage_halved_on_success: *is_damage_halved_on_success,
                },
                Effect::OnlyIf {
                    requirement,
                    effects,
                } => Effect::OnlyIf {
                    requirement: *requirement,
                    effects: Effect::strengthened(effects, additional_dice, additional_amount),
                },
                Effect::RolledDamage { .. }
                | Effect::ApplyCondition { .. }
                | Effect::StartSpell { .. } => effect.clone(),
            });
        }
        strengthened_effects
    }

    pub fn with_damage_rolled(effects: &[Effect], dice_roller: &mut DiceRoller) -> Vec<Effect> {
        let mut rolled_effects: Vec<Effect> = Vec::new();
        for effect in effects {
            rolled_effects.push(match effect {
                Effect::Damage { dice, damage_type } => Effect::RolledDamage {
                    damage_roll: dice_roller.roll(*dice),
                    damage_type: *damage_type,
                },
                Effect::RequireSavingThrow {
                    saving_throw,
                    failure_effects,
                    is_damage_halved_on_success,
                } => Effect::RequireSavingThrow {
                    saving_throw: *saving_throw,
                    failure_effects: Effect::with_damage_rolled(failure_effects, dice_roller),
                    is_damage_halved_on_success: *is_damage_halved_on_success,
                },
                Effect::OnlyIf {
                    requirement,
                    effects,
                } => Effect::OnlyIf {
                    requirement: *requirement,
                    effects: Effect::with_damage_rolled(effects, dice_roller),
                },
                Effect::RolledDamage { .. }
                | Effect::Heal { .. }
                | Effect::ApplyCondition { .. }
                | Effect::StartSpell { .. } => effect.clone(),
            });
        }
        rolled_effects
    }
}
