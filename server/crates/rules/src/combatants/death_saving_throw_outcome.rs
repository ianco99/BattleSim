use std::fmt;

use serde::{Deserialize, Serialize};

use crate::dice::D20Roll;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeathSavingThrowOutcome {
    Success,
    Failure,
    TwoFailures,
    RegainOneHitPoint,
}

impl DeathSavingThrowOutcome {
    const DIFFICULTY_CLASS: i64 = 10;

    pub fn from_roll(
        death_saving_throw_roll: D20Roll,
        death_saving_throw_total: i64,
    ) -> DeathSavingThrowOutcome {
        if death_saving_throw_roll.is_natural_twenty() {
            return DeathSavingThrowOutcome::RegainOneHitPoint;
        }

        if death_saving_throw_roll.is_natural_one() {
            return DeathSavingThrowOutcome::TwoFailures;
        }

        if death_saving_throw_total >= DeathSavingThrowOutcome::DIFFICULTY_CLASS {
            return DeathSavingThrowOutcome::Success;
        }

        DeathSavingThrowOutcome::Failure
    }
}

impl fmt::Display for DeathSavingThrowOutcome {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeathSavingThrowOutcome::Success => write!(formatter, "success"),
            DeathSavingThrowOutcome::Failure => write!(formatter, "failure"),
            DeathSavingThrowOutcome::TwoFailures => write!(formatter, "two failures"),
            DeathSavingThrowOutcome::RegainOneHitPoint => {
                write!(formatter, "regains 1 hit point")
            }
        }
    }
}
