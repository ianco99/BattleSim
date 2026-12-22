use std::fmt;

use serde::{Deserialize, Serialize};

use crate::rulesets::{Ruleset, Srd51Ruleset, Srd52Ruleset};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Edition {
    #[serde(rename = "srd-5.1")]
    Srd51,
    #[serde(rename = "srd-5.2")]
    Srd52,
}

impl Edition {
    pub const ALL: [Edition; 2] = [Edition::Srd51, Edition::Srd52];

    pub fn id(&self) -> &'static str {
        match self {
            Edition::Srd51 => "srd-5.1",
            Edition::Srd52 => "srd-5.2",
        }
    }

    pub fn create_ruleset(&self) -> Box<dyn Ruleset> {
        match self {
            Edition::Srd51 => Box::new(Srd51Ruleset),
            Edition::Srd52 => Box::new(Srd52Ruleset),
        }
    }
}

impl fmt::Display for Edition {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Edition::Srd51 => write!(formatter, "SRD 5.1 (2014)"),
            Edition::Srd52 => write!(formatter, "SRD 5.2 (2024)"),
        }
    }
}
