use std::fmt;

use crate::dice::D20Roll;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeathSavingThrowOutcome {
    Success,
    Failure,
    TwoFailures,
    RegainOneHitPoint,
}

impl DeathSavingThrowOutcome {
    const DIFFICULTY_CLASS: u32 = 10;

    pub fn from_roll(death_saving_throw_roll: D20Roll) -> DeathSavingThrowOutcome {
        if death_saving_throw_roll.is_natural_twenty() {
            return DeathSavingThrowOutcome::RegainOneHitPoint;
        }

        if death_saving_throw_roll.is_natural_one() {
            return DeathSavingThrowOutcome::TwoFailures;
        }

        if death_saving_throw_roll.kept_die_result() >= DeathSavingThrowOutcome::DIFFICULTY_CLASS {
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
