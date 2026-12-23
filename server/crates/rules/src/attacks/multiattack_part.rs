use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(deny_unknown_fields)]
pub struct MultiattackPart {
    pub option_names: Vec<String>,
    pub count: u32,
    #[serde(default)]
    pub is_tradable_for_maneuver: bool,
}

impl MultiattackPart {
    const ALTERNATIVE_SEPARATOR: &str = " or ";

    pub fn includes(&self, option_name: &str) -> bool {
        for included_option_name in &self.option_names {
            if included_option_name == option_name {
                return true;
            }
        }
        false
    }
}

impl fmt::Display for MultiattackPart {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let option_names: String = self
            .option_names
            .join(MultiattackPart::ALTERNATIVE_SEPARATOR);
        if self.count == 1 {
            return write!(formatter, "{option_names}");
        }
        write!(formatter, "{option_names} x{}", self.count)
    }
}
