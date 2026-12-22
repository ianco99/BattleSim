use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum MovementKind {
    Burrowing,
    Climbing,
    Flying,
    Swimming,
}

impl fmt::Display for MovementKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name: &str = match self {
            MovementKind::Burrowing => "burrowing",
            MovementKind::Climbing => "climbing",
            MovementKind::Flying => "flying",
            MovementKind::Swimming => "swimming",
        };
        write!(formatter, "{name}")
    }
}
