use std::fmt;

use serde::{Deserialize, Serialize};

use crate::combatants::{Ability, Skill};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(deny_unknown_fields)]
pub struct AbilityCheck {
    pub ability: Ability,
    pub difficulty_class: u32,
    #[serde(default)]
    pub skill: Option<Skill>,
}

impl fmt::Display for AbilityCheck {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "DC {} {}", self.difficulty_class, self.ability)?;
        if let Some(skill) = self.skill {
            write!(formatter, " ({skill:?})")?;
        }
        write!(formatter, " check")
    }
}
