use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HitPoints {
    current: u32,
    maximum: u32,
    temporary: u32,
}

impl HitPoints {
    pub fn new(maximum: u32) -> HitPoints {
        HitPoints {
            current: maximum,
            maximum,
            temporary: 0,
        }
    }

    pub fn current(&self) -> u32 {
        self.current
    }

    pub fn maximum(&self) -> u32 {
        self.maximum
    }

    pub fn temporary(&self) -> u32 {
        self.temporary
    }

    pub fn missing(&self) -> u32 {
        self.maximum - self.current
    }

    pub fn is_bloodied(&self) -> bool {
        self.current <= self.maximum / 2
    }

    pub fn is_at_zero(&self) -> bool {
        self.current == 0
    }

    pub fn damage_beyond_temporary(&self, amount: u32) -> u32 {
        amount.saturating_sub(self.temporary)
    }

    pub fn after_damage(&self, amount: u32) -> HitPoints {
        HitPoints {
            current: self
                .current
                .saturating_sub(self.damage_beyond_temporary(amount)),
            temporary: self.temporary.saturating_sub(amount),
            ..*self
        }
    }

    pub fn after_healing(&self, amount: u32) -> HitPoints {
        HitPoints {
            current: self.current.saturating_add(amount).min(self.maximum),
            ..*self
        }
    }

    pub fn with_maximum(&self, maximum: u32) -> HitPoints {
        HitPoints {
            current: self.current.min(maximum),
            maximum,
            ..*self
        }
    }

    pub fn with_current(&self, current: u32) -> HitPoints {
        HitPoints {
            current: current.min(self.maximum),
            ..*self
        }
    }

    pub fn with_temporary(&self, temporary: u32) -> HitPoints {
        HitPoints { temporary, ..*self }
    }
}
