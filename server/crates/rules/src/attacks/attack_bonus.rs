use std::fmt;

use serde::{Deserialize, Serialize};

use crate::combatants::{Ability, AbilityScores};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum AttackBonus {
    Calculated {
        ability: Ability,
        is_proficient: bool,
        #[serde(default)]
        extra_bonus: i64,
    },
    Set {
        value: i64,
    },
}

impl AttackBonus {
    pub fn is_from_strength(&self) -> bool {
        match self {
            AttackBonus::Calculated { ability, .. } => *ability == Ability::Strength,
            AttackBonus::Set { .. } => true,
        }
    }

    pub fn value(&self, ability_scores: &AbilityScores, proficiency_bonus: u32) -> i64 {
        match *self {
            AttackBonus::Set { value } => value,
            AttackBonus::Calculated {
                ability,
                is_proficient,
                extra_bonus,
            } => {
                let mut attack_bonus: i64 = ability_scores.modifier(ability) + extra_bonus;
                if is_proficient {
                    attack_bonus += i64::from(proficiency_bonus);
                }
                attack_bonus
            }
        }
    }
}

impl fmt::Display for AttackBonus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            AttackBonus::Set { value } => write!(formatter, "set to {value:+}"),
            AttackBonus::Calculated {
                ability,
                is_proficient,
                extra_bonus,
            } => {
                write!(formatter, "{ability} modifier")?;
                if is_proficient {
                    write!(formatter, " + proficiency bonus")?;
                }
                if extra_bonus != 0 {
                    write!(formatter, " {extra_bonus:+}")?;
                }
                Ok(())
            }
        }
    }
}
