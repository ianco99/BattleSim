use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ruleset {
    Srd51,
    Srd52,
}

impl fmt::Display for Ruleset {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Ruleset::Srd51 => write!(formatter, "SRD 5.1 (2014)"),
            Ruleset::Srd52 => write!(formatter, "SRD 5.2 (2024)"),
        }
    }
}
