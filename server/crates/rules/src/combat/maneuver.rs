use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum Maneuver {
    Grapple,
    KnockProne,
    PushAway,
}

impl fmt::Display for Maneuver {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let description: &str = match self {
            Maneuver::Grapple => "grapple",
            Maneuver::KnockProne => "knock down",
            Maneuver::PushAway => "push away",
        };
        write!(formatter, "{description}")
    }
}
