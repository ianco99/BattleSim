use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(transparent)]
pub struct AreaID(u32);

impl AreaID {
    pub fn new(value: u32) -> AreaID {
        AreaID(value)
    }

    pub fn value(&self) -> u32 {
        self.0
    }
}

impl fmt::Display for AreaID {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0)
    }
}
