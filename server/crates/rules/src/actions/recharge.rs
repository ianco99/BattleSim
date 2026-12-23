use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(deny_unknown_fields)]
pub struct Recharge {
    pub lowest_roll: u32,
}

impl Recharge {
    pub const DIE_SIDES: u32 = 6;
    const LOWEST_ROLL_THAT_CAN_FAIL: u32 = 2;

    pub fn is_possible(&self) -> bool {
        (Recharge::LOWEST_ROLL_THAT_CAN_FAIL..=Recharge::DIE_SIDES).contains(&self.lowest_roll)
    }

    pub fn is_regained_with(&self, die_result: u32) -> bool {
        die_result >= self.lowest_roll
    }
}

impl fmt::Display for Recharge {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.lowest_roll == Recharge::DIE_SIDES {
            return write!(formatter, "recharge {}", self.lowest_roll);
        }
        write!(
            formatter,
            "recharge {}-{}",
            self.lowest_roll,
            Recharge::DIE_SIDES
        )
    }
}
