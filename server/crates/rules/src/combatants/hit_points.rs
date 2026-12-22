#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HitPoints {
    current: u32,
    maximum: u32,
}

impl HitPoints {
    pub fn new(maximum: u32) -> HitPoints {
        HitPoints {
            current: maximum,
            maximum,
        }
    }

    pub fn current(&self) -> u32 {
        self.current
    }

    pub fn maximum(&self) -> u32 {
        self.maximum
    }

    pub fn is_at_zero(&self) -> bool {
        self.current == 0
    }

    pub fn after_damage(&self, amount: u32) -> HitPoints {
        HitPoints {
            current: self.current.saturating_sub(amount),
            maximum: self.maximum,
        }
    }

    pub fn after_healing(&self, amount: u32) -> HitPoints {
        HitPoints {
            current: self.current.saturating_add(amount).min(self.maximum),
            maximum: self.maximum,
        }
    }

    pub fn with_maximum(&self, maximum: u32) -> HitPoints {
        HitPoints {
            current: self.current.min(maximum),
            maximum,
        }
    }

    pub fn with_current(&self, current: u32) -> HitPoints {
        HitPoints {
            current: current.min(self.maximum),
            maximum: self.maximum,
        }
    }
}
