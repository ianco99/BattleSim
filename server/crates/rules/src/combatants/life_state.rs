use std::fmt;

use serde::{Deserialize, Serialize};

use crate::combatants::DeathSavingThrowOutcome;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum LifeState {
    Alive,
    Dying { successes: u32, failures: u32 },
    Stable,
    Dead,
}

impl LifeState {
    pub const BARELY_DYING: LifeState = LifeState::Dying {
        successes: 0,
        failures: 0,
    };
    pub const DEATH_SAVING_THROWS_TO_SETTLE: u32 = 3;
    const FAILURES_FROM_DAMAGE: u32 = 1;
    const FAILURES_FROM_CRITICAL_HIT: u32 = 2;

    pub fn is_alive(&self) -> bool {
        *self == LifeState::Alive
    }

    pub fn is_down(&self) -> bool {
        *self != LifeState::Alive
    }

    pub fn after_death_saving_throw(&self, outcome: DeathSavingThrowOutcome) -> LifeState {
        let (successes, failures): (u32, u32) = match *self {
            LifeState::Dying {
                successes,
                failures,
            } => (successes, failures),
            other_life_state => return other_life_state,
        };

        match outcome {
            DeathSavingThrowOutcome::RegainOneHitPoint => LifeState::Alive,
            DeathSavingThrowOutcome::Success => LifeState::settle(successes + 1, failures),
            DeathSavingThrowOutcome::Failure => LifeState::settle(successes, failures + 1),
            DeathSavingThrowOutcome::TwoFailures => LifeState::settle(successes, failures + 2),
        }
    }

    pub fn after_damage_at_zero_hit_points(&self, is_critical_hit: bool) -> LifeState {
        let failures_added: u32 = if is_critical_hit {
            LifeState::FAILURES_FROM_CRITICAL_HIT
        } else {
            LifeState::FAILURES_FROM_DAMAGE
        };

        match *self {
            LifeState::Dying {
                successes,
                failures,
            } => LifeState::settle(successes, failures + failures_added),
            LifeState::Stable => LifeState::settle(0, failures_added),
            other_life_state => other_life_state,
        }
    }

    fn settle(successes: u32, failures: u32) -> LifeState {
        if failures >= LifeState::DEATH_SAVING_THROWS_TO_SETTLE {
            return LifeState::Dead;
        }

        if successes >= LifeState::DEATH_SAVING_THROWS_TO_SETTLE {
            return LifeState::Stable;
        }

        LifeState::Dying {
            successes,
            failures,
        }
    }
}

impl fmt::Display for LifeState {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LifeState::Alive => write!(formatter, "alive"),
            LifeState::Dying {
                successes,
                failures,
            } => write!(
                formatter,
                "dying ({successes}/{} successes, {failures}/{} failures)",
                LifeState::DEATH_SAVING_THROWS_TO_SETTLE,
                LifeState::DEATH_SAVING_THROWS_TO_SETTLE
            ),
            LifeState::Stable => write!(formatter, "stable"),
            LifeState::Dead => write!(formatter, "dead"),
        }
    }
}
