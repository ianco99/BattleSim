use serde::{Deserialize, Serialize};

use crate::attacks::AttackRange;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpellAttackKind {
    Melee,
    Ranged,
}

impl SpellAttackKind {
    pub fn attack_range(&self, range_in_feet: u32) -> AttackRange {
        match self {
            SpellAttackKind::Melee => AttackRange::Melee {
                reach_in_feet: range_in_feet,
            },
            SpellAttackKind::Ranged => AttackRange::Ranged {
                normal_range_in_feet: range_in_feet,
                long_range_in_feet: range_in_feet,
            },
        }
    }
}
