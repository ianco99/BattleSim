use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CombatantID(u32);

impl CombatantID {
    pub fn new(value: u32) -> CombatantID {
        CombatantID(value)
    }

    pub fn value(&self) -> u32 {
        self.0
    }
}

impl fmt::Display for CombatantID {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0)
    }
}
