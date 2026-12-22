use std::fmt;

use serde::{Deserialize, Serialize};

use crate::dice::D20Roll;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttackOutcome {
    Miss,
    Hit,
    CriticalHit,
}

impl AttackOutcome {
    pub const USUAL_LOWEST_CRITICAL_ROLL: u32 = 20;

    pub fn from_attack_roll(
        attack_roll: D20Roll,
        attack_total: i64,
        target_armor_class: u32,
        lowest_critical_roll: u32,
    ) -> AttackOutcome {
        if attack_roll.kept_die_result() >= lowest_critical_roll {
            return AttackOutcome::CriticalHit;
        }

        if attack_roll.is_natural_one() {
            return AttackOutcome::Miss;
        }

        if attack_total >= i64::from(target_armor_class) {
            return AttackOutcome::Hit;
        }

        AttackOutcome::Miss
    }
}

impl fmt::Display for AttackOutcome {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AttackOutcome::Miss => write!(formatter, "miss"),
            AttackOutcome::Hit => write!(formatter, "hit"),
            AttackOutcome::CriticalHit => write!(formatter, "critical hit"),
        }
    }
}
