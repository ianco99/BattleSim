use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SideID(u32);

impl SideID {
    pub fn new(value: u32) -> SideID {
        SideID(value)
    }

    pub fn value(&self) -> u32 {
        self.0
    }
}

impl fmt::Display for SideID {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0)
    }
}
