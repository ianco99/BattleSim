use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum ActionOption {
    Attack { attack_index: usize },
    SpecialAction { special_action_index: usize },
    Spell { spell_index: usize },
    Trait { trait_index: usize },
    Improvised,
}

impl ActionOption {
    pub fn is_attack(&self) -> bool {
        matches!(self, ActionOption::Attack { .. })
    }

    pub fn is_spell(&self) -> bool {
        matches!(self, ActionOption::Spell { .. })
    }
}

impl fmt::Display for ActionOption {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ActionOption::Attack { attack_index } => write!(formatter, "attack {attack_index}"),
            ActionOption::SpecialAction {
                special_action_index,
            } => write!(formatter, "special action {special_action_index}"),
            ActionOption::Spell { spell_index } => write!(formatter, "spell {spell_index}"),
            ActionOption::Trait { trait_index } => write!(formatter, "trait {trait_index}"),
            ActionOption::Improvised => write!(formatter, "an improvised effect"),
        }
    }
}
