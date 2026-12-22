use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum SpellRange {
    #[serde(rename = "self")]
    Caster,
    Touch,
    Distance {
        in_feet: u32,
    },
}

impl SpellRange {
    const TOUCH_IN_FEET: u32 = 5;

    pub fn in_feet(&self) -> u32 {
        match *self {
            SpellRange::Caster => 0,
            SpellRange::Touch => SpellRange::TOUCH_IN_FEET,
            SpellRange::Distance { in_feet } => in_feet,
        }
    }
}

impl fmt::Display for SpellRange {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SpellRange::Caster => write!(formatter, "self"),
            SpellRange::Touch => write!(formatter, "touch"),
            SpellRange::Distance { in_feet } => write!(formatter, "{in_feet} ft"),
        }
    }
}
