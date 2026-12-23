use serde::{Deserialize, Serialize};

use crate::battlefields::Position;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
pub struct OccupiedSpace {
    position: Position,
    side_in_feet: u32,
}

impl OccupiedSpace {
    pub const SMALLEST_SIDE_IN_FEET: u32 = 5;

    pub fn new(position: Position, side_in_feet: u32) -> OccupiedSpace {
        OccupiedSpace {
            position,
            side_in_feet,
        }
    }

    pub fn position(&self) -> Position {
        self.position
    }

    pub fn side_in_feet(&self) -> u32 {
        self.side_in_feet
    }

    pub fn moved_to(&self, position: Position) -> OccupiedSpace {
        OccupiedSpace::new(position, self.side_in_feet)
    }
}
