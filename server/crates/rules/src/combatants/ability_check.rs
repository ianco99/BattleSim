use std::fmt;

use serde::{Deserialize, Serialize};

use crate::combatants::Ability;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(deny_unknown_fields)]
pub struct AbilityCheck {
    pub ability: Ability,
    pub difficulty_class: u32,
}

impl fmt::Display for AbilityCheck {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "DC {} {} check",
            self.difficulty_class, self.ability
        )
    }
}
