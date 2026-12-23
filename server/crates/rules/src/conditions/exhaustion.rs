use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Exhaustion {
    level: u32,
}

impl Exhaustion {
    pub const DEADLY_LEVEL: u32 = 6;

    pub fn new(level: u32) -> Exhaustion {
        Exhaustion { level }
    }

    pub fn level(&self) -> u32 {
        self.level
    }

    pub fn is_deadly(&self) -> bool {
        self.level >= Exhaustion::DEADLY_LEVEL
    }
}
