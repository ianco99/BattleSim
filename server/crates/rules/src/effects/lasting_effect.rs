use std::fmt;

use serde::{Deserialize, Serialize};

use crate::actions::BasicAction;
use crate::attacks::{AttackFilter, DamageType};
use crate::combatants::{Ability, CreatureType};
use crate::conditions::ConditionKind;
use crate::dice::DiceExpression;
use crate::effects::{Effect, TurnMoment};
use crate::spells::RepeatableSpell;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum LastingEffect {
    RollBonus {
        dice: DiceExpression,
    },
    RollPenalty {
        dice: DiceExpression,
    },
    AttackRollBonus {
        dice: DiceExpression,
    },
    SavingThrowBonus {
        dice: DiceExpression,
    },
    ArmorClassBonus {
        amount: u32,
    },
    BaseArmorClassWithoutArmor {
        amount: u32,
    },
    MinimumArmorClass {
        amount: u32,
    },
    ImposeCondition {
        condition: ConditionKind,
    },
    AttackersHaveAdvantage,
    AttackersHaveDisadvantage,
    AttackersOfTypesHaveDisadvantage {
        creature_types: Vec<CreatureType>,
    },
    SourceHasAdvantage,
    AttackAdvantage {
        #[serde(default)]
        filter: AttackFilter,
    },
    AttackDisadvantage,
    SavingThrowAdvantage {
        abilities: Vec<Ability>,
    },
    SavingThrowDisadvantage {
        abilities: Vec<Ability>,
    },
    ImmunityToSpell {
        spell_id: String,
    },
    DamageResistance {
        damage_types: Vec<DamageType>,
    },
    DamageImmunity {
        damage_types: Vec<DamageType>,
    },
    ConditionImmunity {
        condition: ConditionKind,
    },
    WeaponDamageBonus {
        amount: u32,
        #[serde(default)]
        filter: AttackFilter,
    },
    WeaponHitEffects {
        effects: Vec<Effect>,
        #[serde(default)]
        filter: AttackFilter,
    },
    ExtraDamageFromSource {
        dice: DiceExpression,
        damage_type: DamageType,
    },
    SpeedBonus {
        in_feet: u32,
    },
    SpeedPenalty {
        in_feet: u32,
    },
    SpeedDoubled,
    SpeedHalved,
    NoReactions,
    NoHealing,
    NoVerbalSpells,
    HeavilyObscured,
    BonusActionOption {
        basic_action: BasicAction,
    },
    DeathWard,
    EachTurn {
        moment: TurnMoment,
        effects: Vec<Effect>,
    },
    CanRepeatSpell {
        repeatable_spell: RepeatableSpell,
    },
}

impl LastingEffect {
    const DAMAGE_TYPE_SEPARATOR: &str = ", ";
    const DESCRIPTION_SEPARATOR: &str = ", ";

    pub fn describe_all(lasting_effects: &[LastingEffect]) -> String {
        let mut descriptions: Vec<String> = Vec::new();
        for lasting_effect in lasting_effects {
            descriptions.push(lasting_effect.to_string());
        }
        descriptions.join(LastingEffect::DESCRIPTION_SEPARATOR)
    }

    fn describe_damage_types(damage_types: &[DamageType]) -> String {
        let mut names: Vec<String> = Vec::new();
        for damage_type in damage_types {
            names.push(damage_type.to_string());
        }
        names.join(LastingEffect::DAMAGE_TYPE_SEPARATOR)
    }

    pub fn strengthened(
        lasting_effects: &[LastingEffect],
        additional_dice: u32,
        additional_amount: i64,
    ) -> Vec<LastingEffect> {
        let mut strengthened_effects: Vec<LastingEffect> = Vec::new();
        for lasting_effect in lasting_effects {
            strengthened_effects.push(match lasting_effect {
                LastingEffect::WeaponHitEffects { effects, filter } => {
                    LastingEffect::WeaponHitEffects {
                        effects: Effect::strengthened(effects, additional_dice, additional_amount),
                        filter: *filter,
                    }
                }
                LastingEffect::EachTurn { moment, effects } => LastingEffect::EachTurn {
                    moment: *moment,
                    effects: Effect::strengthened(effects, additional_dice, additional_amount),
                },
                _ => lasting_effect.clone(),
            });
        }
        strengthened_effects
    }

    pub fn is_any_harmful(lasting_effects: &[LastingEffect]) -> bool {
        for lasting_effect in lasting_effects {
            if lasting_effect.is_harmful() {
                return true;
            }
        }
        false
    }

    pub fn is_harmful(&self) -> bool {
        match self {
            LastingEffect::RollPenalty { .. }
            | LastingEffect::AttackersHaveAdvantage
            | LastingEffect::SourceHasAdvantage
            | LastingEffect::AttackDisadvantage
            | LastingEffect::SavingThrowDisadvantage { .. }
            | LastingEffect::ExtraDamageFromSource { .. }
            | LastingEffect::SpeedPenalty { .. }
            | LastingEffect::SpeedHalved
            | LastingEffect::NoReactions
            | LastingEffect::NoHealing
            | LastingEffect::NoVerbalSpells => true,
            LastingEffect::ImposeCondition { condition } => *condition != ConditionKind::Invisible,
            LastingEffect::EachTurn { effects, .. } => Effect::is_any_harmful(effects),
            LastingEffect::RollBonus { .. }
            | LastingEffect::AttackRollBonus { .. }
            | LastingEffect::SavingThrowBonus { .. }
            | LastingEffect::ArmorClassBonus { .. }
            | LastingEffect::BaseArmorClassWithoutArmor { .. }
            | LastingEffect::MinimumArmorClass { .. }
            | LastingEffect::AttackersHaveDisadvantage
            | LastingEffect::AttackersOfTypesHaveDisadvantage { .. }
            | LastingEffect::AttackAdvantage { .. }
            | LastingEffect::SavingThrowAdvantage { .. }
            | LastingEffect::ImmunityToSpell { .. }
            | LastingEffect::DamageResistance { .. }
            | LastingEffect::DamageImmunity { .. }
            | LastingEffect::ConditionImmunity { .. }
            | LastingEffect::WeaponDamageBonus { .. }
            | LastingEffect::WeaponHitEffects { .. }
            | LastingEffect::SpeedBonus { .. }
            | LastingEffect::SpeedDoubled
            | LastingEffect::HeavilyObscured
            | LastingEffect::BonusActionOption { .. }
            | LastingEffect::DeathWard
            | LastingEffect::CanRepeatSpell { .. } => false,
        }
    }

    pub fn imposed_condition_kinds(lasting_effects: &[LastingEffect]) -> Vec<ConditionKind> {
        let mut condition_kinds: Vec<ConditionKind> = Vec::new();
        for lasting_effect in lasting_effects {
            if let LastingEffect::ImposeCondition { condition } = lasting_effect {
                condition_kinds.push(*condition);
            }
        }
        condition_kinds
    }
}

impl fmt::Display for LastingEffect {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LastingEffect::RollBonus { dice } => {
                write!(formatter, "+{dice} on attack rolls and saving throws")
            }
            LastingEffect::RollPenalty { dice } => {
                write!(formatter, "-{dice} on attack rolls and saving throws")
            }
            LastingEffect::AttackRollBonus { dice } => {
                write!(formatter, "+{dice} on attack rolls")
            }
            LastingEffect::SavingThrowBonus { dice } => {
                write!(formatter, "+{dice} on saving throws")
            }
            LastingEffect::ArmorClassBonus { amount } => write!(formatter, "+{amount} AC"),
            LastingEffect::BaseArmorClassWithoutArmor { amount } => {
                write!(formatter, "AC {amount} + Dexterity without armor")
            }
            LastingEffect::MinimumArmorClass { amount } => {
                write!(formatter, "AC of at least {amount}")
            }
            LastingEffect::ImposeCondition { condition } => write!(formatter, "{condition:?}"),
            LastingEffect::AttackersHaveAdvantage => {
                write!(formatter, "attacks against them have advantage")
            }
            LastingEffect::AttackersHaveDisadvantage => {
                write!(formatter, "attacks against them have disadvantage")
            }
            LastingEffect::AttackersOfTypesHaveDisadvantage { creature_types } => write!(
                formatter,
                "attacks against them by {creature_types:?} have disadvantage"
            ),
            LastingEffect::SourceHasAdvantage => {
                write!(formatter, "the attacker has advantage against them")
            }
            LastingEffect::AttackAdvantage { .. } => write!(formatter, "advantage on attacks"),
            LastingEffect::AttackDisadvantage => write!(formatter, "disadvantage on attacks"),
            LastingEffect::SavingThrowAdvantage { .. } => {
                write!(formatter, "advantage on some saving throws")
            }
            LastingEffect::SavingThrowDisadvantage { .. } => {
                write!(formatter, "disadvantage on some saving throws")
            }
            LastingEffect::ImmunityToSpell { spell_id } => {
                write!(formatter, "immune to {}", spell_id.replace('-', " "))
            }
            LastingEffect::DamageResistance { damage_types } => write!(
                formatter,
                "resistant to {}",
                LastingEffect::describe_damage_types(damage_types)
            ),
            LastingEffect::DamageImmunity { damage_types } => write!(
                formatter,
                "immune to {}",
                LastingEffect::describe_damage_types(damage_types)
            ),
            LastingEffect::ConditionImmunity { condition } => {
                write!(formatter, "cannot be {condition:?}")
            }
            LastingEffect::WeaponDamageBonus { amount, .. } => {
                write!(formatter, "+{amount} weapon damage")
            }
            LastingEffect::WeaponHitEffects { .. } => write!(formatter, "stronger weapon hits"),
            LastingEffect::ExtraDamageFromSource { dice, damage_type } => {
                write!(formatter, "{dice} extra {damage_type} damage when hit")
            }
            LastingEffect::SpeedBonus { in_feet } => write!(formatter, "+{in_feet} ft speed"),
            LastingEffect::SpeedPenalty { in_feet } => write!(formatter, "-{in_feet} ft speed"),
            LastingEffect::SpeedDoubled => write!(formatter, "doubled speed"),
            LastingEffect::SpeedHalved => write!(formatter, "halved speed"),
            LastingEffect::NoReactions => write!(formatter, "no reactions"),
            LastingEffect::NoHealing => write!(formatter, "no healing"),
            LastingEffect::NoVerbalSpells => write!(formatter, "no spells with words"),
            LastingEffect::HeavilyObscured => {
                write!(formatter, "hidden from sight and unable to see out")
            }
            LastingEffect::BonusActionOption { basic_action } => {
                write!(formatter, "{basic_action} as a bonus action")
            }
            LastingEffect::DeathWard => write!(formatter, "saved from death once"),
            LastingEffect::CanRepeatSpell { .. } => write!(formatter, "it can act again"),
            LastingEffect::EachTurn {
                moment: TurnMoment::Start,
                ..
            } => write!(formatter, "something happens when each turn starts"),
            LastingEffect::EachTurn {
                moment: TurnMoment::End,
                ..
            } => write!(formatter, "something happens when each turn ends"),
        }
    }
}
