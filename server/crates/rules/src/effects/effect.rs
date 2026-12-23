use std::fmt;

use serde::{Deserialize, Serialize};

use crate::actions::BasicAction;
use crate::attacks::DamageType;
use crate::combatants::{Combatant, SavingThrow};
use crate::conditions::{ConditionDuration, ConditionKind};
use crate::dice::{DiceExpression, DiceRoll, DiceRoller};
use crate::effects::{EffectContext, EffectRequirement, LastingEffect, LastingEffectGroup};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Effect {
    Damage {
        dice: DiceExpression,
        damage_type: DamageType,
    },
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
    StartLastingEffects {
        lasting_effect_group: LastingEffectGroup,
    },
    GrantTemporaryHitPoints {
        dice: DiceExpression,
    },
    IncreaseMaximumHitPoints {
        amount: u32,
    },
    HealFromResource {
        resource: String,
    },
    EndCondition {
        condition: ConditionKind,
    },
    EndFirstCondition {
        conditions: Vec<ConditionKind>,
    },
    Stabilize,
    Die,
    GrantAction,
    LoseAction,
    LoseBonusAction,
    LoseConcentration,
    TakeBasicAction {
        basic_action: BasicAction,
    },
    GrantAttacks {
        attack_name: String,
        count: u32,
    },
    MakeAttack {
        attack_name: String,
    },
    Push {
        distance_in_feet: u32,
    },
    Pull {
        distance_in_feet: u32,
    },
    ReduceMaximumHitPointsByDamage {
        #[serde(default)]
        damage_type: Option<DamageType>,
    },
    HealSourceByDamage {
        #[serde(default)]
        damage_type: Option<DamageType>,
        #[serde(default)]
        is_halved: bool,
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
    const DESCRIPTION_SEPARATOR: &str = ", ";

    pub fn describe_all(effects: &[Effect]) -> String {
        let mut descriptions: Vec<String> = Vec::new();
        for effect in effects {
            descriptions.push(effect.to_string());
        }
        descriptions.join(Effect::DESCRIPTION_SEPARATOR)
    }

    pub fn applicable_among<'effects>(
        effects: &'effects [Effect],
        target: &Combatant,
        source: &Combatant,
        context: EffectContext,
    ) -> Vec<&'effects Effect> {
        let mut applicable_effects: Vec<&'effects Effect> = Vec::new();
        for effect in effects {
            match effect {
                Effect::OnlyIf {
                    requirement,
                    effects,
                } => {
                    if requirement.is_met(target, source, context) {
                        applicable_effects
                            .extend(Effect::applicable_among(effects, target, source, context));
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
                Effect::Heal { .. }
                | Effect::GrantTemporaryHitPoints { .. }
                | Effect::IncreaseMaximumHitPoints { .. }
                | Effect::HealFromResource { .. }
                | Effect::HealSourceByDamage { .. }
                | Effect::EndCondition { .. }
                | Effect::EndFirstCondition { .. }
                | Effect::Stabilize
                | Effect::GrantAction
                | Effect::TakeBasicAction { .. }
                | Effect::GrantAttacks { .. } => false,
                Effect::OnlyIf { effects, .. } => Effect::is_any_harmful(effects),
                Effect::StartLastingEffects {
                    lasting_effect_group,
                } => LastingEffect::is_any_harmful(&lasting_effect_group.effects),
                Effect::Damage { .. }
                | Effect::RolledDamage { .. }
                | Effect::ApplyCondition { .. }
                | Effect::RequireSavingThrow { .. }
                | Effect::Die
                | Effect::LoseAction
                | Effect::LoseBonusAction
                | Effect::LoseConcentration
                | Effect::MakeAttack { .. }
                | Effect::ReduceMaximumHitPointsByDamage { .. }
                | Effect::Pull { .. }
                | Effect::Push { .. } => true,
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
                Effect::GrantTemporaryHitPoints { dice } => Effect::GrantTemporaryHitPoints {
                    dice: dice.strengthened(additional_dice, additional_amount),
                },
                Effect::IncreaseMaximumHitPoints { amount } => Effect::IncreaseMaximumHitPoints {
                    amount: amount.saturating_add(u32::try_from(additional_amount).unwrap_or(0)),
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
                    requirement: requirement.clone(),
                    effects: Effect::strengthened(effects, additional_dice, additional_amount),
                },
                _ => effect.clone(),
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
                    requirement: requirement.clone(),
                    effects: Effect::with_damage_rolled(effects, dice_roller),
                },
                _ => effect.clone(),
            });
        }
        rolled_effects
    }

    pub fn condition_kinds_in(effects: &[Effect]) -> Vec<ConditionKind> {
        let mut condition_kinds: Vec<ConditionKind> = Vec::new();
        for effect in effects {
            match effect {
                Effect::ApplyCondition { condition, .. } => condition_kinds.push(*condition),
                Effect::StartLastingEffects {
                    lasting_effect_group,
                } => condition_kinds.extend(LastingEffect::imposed_condition_kinds(
                    &lasting_effect_group.effects,
                )),
                Effect::OnlyIf { effects, .. } => {
                    condition_kinds.extend(Effect::condition_kinds_in(effects));
                }
                _ => {}
            }
        }
        condition_kinds
    }

    pub fn first_damage_type_in(effects: &[Effect]) -> Option<DamageType> {
        for effect in effects {
            if let Effect::Damage { damage_type, .. } = effect {
                return Some(*damage_type);
            }
        }
        None
    }

    pub fn first_damage_die_in(effects: &[Effect]) -> Option<u32> {
        for effect in effects {
            if let Effect::Damage { dice, .. } = effect
                && dice.dice_count() > 0
            {
                return Some(dice.die_sides());
            }
        }
        None
    }

    pub fn with_first_damage_strengthened(
        effects: &[Effect],
        additional_dice: u32,
        additional_amount: i64,
    ) -> Vec<Effect> {
        let mut is_strengthened: bool = false;
        let mut strengthened_effects: Vec<Effect> = Vec::new();
        for effect in effects {
            match effect {
                Effect::Damage { dice, damage_type } if !is_strengthened => {
                    is_strengthened = true;
                    strengthened_effects.push(Effect::Damage {
                        dice: dice.strengthened(additional_dice, additional_amount),
                        damage_type: *damage_type,
                    });
                }
                _ => strengthened_effects.push(effect.clone()),
            }
        }
        strengthened_effects
    }

    pub fn is_any_already_rolled(effects: &[Effect]) -> bool {
        for effect in effects {
            let is_already_rolled: bool = match effect {
                Effect::RolledDamage { .. } => true,
                Effect::OnlyIf { effects, .. } => Effect::is_any_already_rolled(effects),
                Effect::RequireSavingThrow {
                    failure_effects, ..
                } => Effect::is_any_already_rolled(failure_effects),
                _ => false,
            };
            if is_already_rolled {
                return true;
            }
        }
        false
    }
}

impl fmt::Display for Effect {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Effect::Damage { dice, damage_type } => write!(formatter, "{dice} {damage_type}"),
            Effect::RolledDamage {
                damage_roll,
                damage_type,
            } => write!(formatter, "{damage_roll} {damage_type}"),
            Effect::Heal { dice } => write!(formatter, "heals {dice}"),
            Effect::ApplyCondition { condition, .. } => write!(formatter, "{condition:?}"),
            Effect::StartLastingEffects {
                lasting_effect_group,
            } => write!(formatter, "{lasting_effect_group}"),
            Effect::GrantTemporaryHitPoints { dice } => {
                write!(formatter, "{dice} temporary hit points")
            }
            Effect::IncreaseMaximumHitPoints { amount } => {
                write!(formatter, "+{amount} hit points and maximum")
            }
            Effect::HealFromResource { resource } => write!(formatter, "heals from {resource}"),
            Effect::EndCondition { condition } => write!(formatter, "ends {condition:?}"),
            Effect::EndFirstCondition { conditions } => {
                let mut names: Vec<String> = Vec::new();
                for condition in conditions {
                    names.push(format!("{condition:?}"));
                }
                write!(formatter, "ends {}", names.join(" or "))
            }
            Effect::Stabilize => write!(formatter, "stabilizes the dying"),
            Effect::Die => write!(formatter, "dies"),
            Effect::GrantAction => write!(formatter, "one more action"),
            Effect::LoseAction => write!(formatter, "loses the action"),
            Effect::LoseBonusAction => write!(formatter, "loses the bonus action"),
            Effect::LoseConcentration => write!(formatter, "loses concentration"),
            Effect::TakeBasicAction { basic_action } => write!(formatter, "{basic_action}"),
            Effect::GrantAttacks { attack_name, count } => {
                write!(formatter, "{count} more attacks with {attack_name}")
            }
            Effect::MakeAttack { attack_name } => write!(formatter, "an attack with {attack_name}"),
            Effect::Push { distance_in_feet } => write!(formatter, "pushed {distance_in_feet} ft"),
            Effect::Pull { distance_in_feet } => write!(formatter, "pulled {distance_in_feet} ft"),
            Effect::ReduceMaximumHitPointsByDamage { .. } => {
                write!(formatter, "maximum hit points reduced by the damage")
            }
            Effect::HealSourceByDamage { .. } => write!(formatter, "the attacker heals"),
            Effect::RequireSavingThrow {
                saving_throw,
                failure_effects,
                is_damage_halved_on_success,
            } => {
                let success: &str = if *is_damage_halved_on_success {
                    " (half damage on a success)"
                } else {
                    ""
                };
                write!(
                    formatter,
                    "{saving_throw} or {}{success}",
                    Effect::describe_all(failure_effects)
                )
            }
            Effect::OnlyIf {
                requirement,
                effects,
            } => write!(formatter, "{} {requirement}", Effect::describe_all(effects)),
        }
    }
}
