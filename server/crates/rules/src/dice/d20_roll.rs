use std::fmt;

use serde::{Deserialize, Serialize};

use crate::dice::AdvantageState;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum D20Roll {
    Normal {
        die_result: u32,
    },
    Advantage {
        first_die_result: u32,
        second_die_result: u32,
    },
    Disadvantage {
        first_die_result: u32,
        second_die_result: u32,
    },
}

impl D20Roll {
    pub const DIE_SIDES: u32 = 20;
    const NATURAL_TWENTY: u32 = 20;
    const NATURAL_ONE: u32 = 1;

    pub fn kept_die_result(&self) -> u32 {
        match *self {
            D20Roll::Normal { die_result } => die_result,
            D20Roll::Advantage {
                first_die_result,
                second_die_result,
            } => first_die_result.max(second_die_result),
            D20Roll::Disadvantage {
                first_die_result,
                second_die_result,
            } => first_die_result.min(second_die_result),
        }
    }

    pub fn advantage_state(&self) -> AdvantageState {
        match self {
            D20Roll::Normal { .. } => AdvantageState::Normal,
            D20Roll::Advantage { .. } => AdvantageState::Advantage,
            D20Roll::Disadvantage { .. } => AdvantageState::Disadvantage,
        }
    }

    pub fn is_natural_twenty(&self) -> bool {
        self.kept_die_result() == D20Roll::NATURAL_TWENTY
    }

    pub fn is_natural_one(&self) -> bool {
        self.kept_die_result() == D20Roll::NATURAL_ONE
    }
}

impl fmt::Display for D20Roll {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            D20Roll::Normal { die_result } => write!(formatter, "{die_result}"),
            D20Roll::Advantage {
                first_die_result,
                second_die_result,
            } => write!(
                formatter,
                "{} (advantage: {first_die_result}, {second_die_result})",
                self.kept_die_result()
            ),
            D20Roll::Disadvantage {
                first_die_result,
                second_die_result,
            } => write!(
                formatter,
                "{} (disadvantage: {first_die_result}, {second_die_result})",
                self.kept_die_result()
            ),
        }
    }
}
