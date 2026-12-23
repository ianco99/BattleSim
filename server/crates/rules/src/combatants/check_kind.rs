use std::fmt;

use serde::{Deserialize, Serialize};

use crate::combatants::{Ability, Skill};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum CheckKind {
    Ability { ability: Ability },
    Skill { skill: Skill },
    SavingThrow { ability: Ability },
}

impl fmt::Display for CheckKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CheckKind::Ability { ability } => write!(formatter, "{ability:?} check"),
            CheckKind::Skill { skill } => write!(formatter, "{skill} check"),
            CheckKind::SavingThrow { ability } => write!(formatter, "{ability:?} saving throw"),
        }
    }
}
