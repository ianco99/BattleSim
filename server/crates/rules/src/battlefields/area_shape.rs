use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum AreaShape {
    Sphere {
        radius_in_feet: u32,
    },
    Square {
        side_in_feet: u32,
    },
    Emanation {
        radius_in_feet: u32,
    },
    Cube {
        side_in_feet: u32,
    },
    Cone {
        length_in_feet: u32,
    },
    Line {
        length_in_feet: u32,
        width_in_feet: u32,
    },
    Wall {
        length_in_feet: u32,
        width_in_feet: u32,
    },
}

impl AreaShape {
    pub fn starts_at_its_user(&self) -> bool {
        self.has_direction() || matches!(self, AreaShape::Emanation { .. })
    }

    pub fn has_direction(&self) -> bool {
        match self {
            AreaShape::Sphere { .. }
            | AreaShape::Square { .. }
            | AreaShape::Emanation { .. }
            | AreaShape::Wall { .. } => false,
            AreaShape::Cube { .. } | AreaShape::Cone { .. } | AreaShape::Line { .. } => true,
        }
    }

    pub fn reach_in_feet(&self) -> u32 {
        match *self {
            AreaShape::Sphere { radius_in_feet } | AreaShape::Emanation { radius_in_feet } => {
                radius_in_feet
            }
            AreaShape::Square { side_in_feet } => side_in_feet / 2,
            AreaShape::Cube { side_in_feet } => side_in_feet,
            AreaShape::Cone { length_in_feet }
            | AreaShape::Line { length_in_feet, .. }
            | AreaShape::Wall { length_in_feet, .. } => length_in_feet,
        }
    }
}

impl fmt::Display for AreaShape {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AreaShape::Sphere { radius_in_feet } => {
                write!(formatter, "{radius_in_feet}-ft-radius sphere")
            }
            AreaShape::Square { side_in_feet } => write!(formatter, "{side_in_feet}-ft square"),
            AreaShape::Emanation { radius_in_feet } => {
                write!(formatter, "{radius_in_feet} ft around the user")
            }
            AreaShape::Cube { side_in_feet } => write!(formatter, "{side_in_feet}-ft cube"),
            AreaShape::Cone { length_in_feet } => write!(formatter, "{length_in_feet}-ft cone"),
            AreaShape::Line {
                length_in_feet,
                width_in_feet,
            } => write!(
                formatter,
                "{length_in_feet}-ft line, {width_in_feet} ft wide"
            ),
            AreaShape::Wall {
                length_in_feet,
                width_in_feet,
            } => write!(
                formatter,
                "{length_in_feet}-ft wall, {width_in_feet} ft thick"
            ),
        }
    }
}
