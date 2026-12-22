use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MultiattackPart {
    pub attack_names: Vec<String>,
    pub count: u32,
    #[serde(default)]
    pub is_tradable_for_maneuver: bool,
}

impl MultiattackPart {
    const ALTERNATIVE_SEPARATOR: &str = " or ";

    pub fn includes(&self, attack_name: &str) -> bool {
        for included_attack_name in &self.attack_names {
            if included_attack_name == attack_name {
                return true;
            }
        }
        false
    }
}

impl fmt::Display for MultiattackPart {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let attack_names: String = self
            .attack_names
            .join(MultiattackPart::ALTERNATIVE_SEPARATOR);
        if self.count == 1 {
            return write!(formatter, "{attack_names}");
        }
        write!(formatter, "{attack_names} x{}", self.count)
    }
}
