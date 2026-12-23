use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum BasicAction {
    Dash,
    Disengage,
    Dodge,
    Help,
    Hide,
}

impl BasicAction {
    pub const ALL: [BasicAction; 5] = [
        BasicAction::Dash,
        BasicAction::Disengage,
        BasicAction::Dodge,
        BasicAction::Help,
        BasicAction::Hide,
    ];
}

impl fmt::Display for BasicAction {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name: &str = match self {
            BasicAction::Dash => "Dash",
            BasicAction::Disengage => "Disengage",
            BasicAction::Dodge => "Dodge",
            BasicAction::Help => "Help",
            BasicAction::Hide => "Hide",
        };
        write!(formatter, "{name}")
    }
}
