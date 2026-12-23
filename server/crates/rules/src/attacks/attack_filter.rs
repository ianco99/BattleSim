use serde::{Deserialize, Serialize};

use crate::attacks::AttackDefinition;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum AttackFilter {
    #[default]
    Any,
    Melee,
    StrengthMelee,
    Ranged,
}

impl AttackFilter {
    pub fn includes(&self, attack: &AttackDefinition) -> bool {
        match self {
            AttackFilter::Any => true,
            AttackFilter::Melee => !attack.range.is_ranged(),
            AttackFilter::StrengthMelee => {
                !attack.range.is_ranged() && attack.attack_bonus.is_from_strength()
            }
            AttackFilter::Ranged => attack.range.is_ranged(),
        }
    }
}
