use serde::{Deserialize, Serialize};

use crate::battlefields::Position;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveStep {
    position: Position,
    movement_cost_in_feet: u32,
}

impl MoveStep {
    pub fn new(position: Position, movement_cost_in_feet: u32) -> MoveStep {
        MoveStep {
            position,
            movement_cost_in_feet,
        }
    }

    pub fn position(&self) -> Position {
        self.position
    }

    pub fn movement_cost_in_feet(&self) -> u32 {
        self.movement_cost_in_feet
    }
}
