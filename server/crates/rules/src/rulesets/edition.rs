use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::rulesets::{Ruleset, Srd51Ruleset, Srd52Ruleset, UnknownEdition};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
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

impl FromStr for Edition {
    type Err = UnknownEdition;

    fn from_str(edition_id: &str) -> Result<Edition, UnknownEdition> {
        for edition in Edition::ALL {
            if edition.id() == edition_id {
                return Ok(edition);
            }
        }
        Err(UnknownEdition {
            edition_id: edition_id.to_string(),
        })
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
