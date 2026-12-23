use std::fmt;

use serde::{Deserialize, Serialize};

use crate::battlefields::{OccupiedSpace, Position};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum CreatureSize {
    Tiny,
    Small,
    Medium,
    Large,
    Huge,
    Gargantuan,
}

impl fmt::Display for CreatureSize {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name: &str = match self {
            CreatureSize::Tiny => "tiny",
            CreatureSize::Small => "small",
            CreatureSize::Medium => "medium",
            CreatureSize::Large => "large",
            CreatureSize::Huge => "huge",
            CreatureSize::Gargantuan => "gargantuan",
        };
        write!(formatter, "{name}")
    }
}

impl CreatureSize {
    pub fn space_side_in_feet(&self) -> u32 {
        match self {
            CreatureSize::Tiny | CreatureSize::Small | CreatureSize::Medium => {
                OccupiedSpace::SMALLEST_SIDE_IN_FEET
            }
            CreatureSize::Large => 10,
            CreatureSize::Huge => 15,
            CreatureSize::Gargantuan => 20,
        }
    }

    pub fn space_at(&self, position: Position) -> OccupiedSpace {
        OccupiedSpace::new(position, self.space_side_in_feet())
    }

    pub fn steps_apart(&self, other: CreatureSize) -> u32 {
        self.rank().abs_diff(other.rank())
    }

    fn rank(&self) -> u32 {
        match self {
            CreatureSize::Tiny => 0,
            CreatureSize::Small => 1,
            CreatureSize::Medium => 2,
            CreatureSize::Large => 3,
            CreatureSize::Huge => 4,
            CreatureSize::Gargantuan => 5,
        }
    }
}
