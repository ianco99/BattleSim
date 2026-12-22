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
}

impl AreaShape {
    pub fn starts_at_its_user(&self) -> bool {
        self.has_direction() || matches!(self, AreaShape::Emanation { .. })
    }

    pub fn has_direction(&self) -> bool {
        match self {
            AreaShape::Sphere { .. } | AreaShape::Square { .. } | AreaShape::Emanation { .. } => {
                false
            }
            AreaShape::Cube { .. } | AreaShape::Cone { .. } | AreaShape::Line { .. } => true,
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
        }
    }
}
