use std::fmt;

use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum AreaShape {
    Sphere {
        radius_in_feet: u32,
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
    pub fn has_direction(&self) -> bool {
        match self {
            AreaShape::Sphere { .. } => false,
            AreaShape::Cone { .. } | AreaShape::Line { .. } => true,
        }
    }
}

impl fmt::Display for AreaShape {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AreaShape::Sphere { radius_in_feet } => {
                write!(formatter, "{radius_in_feet}-ft-radius sphere")
            }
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
