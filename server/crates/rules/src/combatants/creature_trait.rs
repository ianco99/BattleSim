use std::fmt;

use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CreatureTrait {
    Aggressive,
    PackTactics,
    UndeadFortitude,
}

impl fmt::Display for CreatureTrait {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name: &str = match self {
            CreatureTrait::Aggressive => "Aggressive",
            CreatureTrait::PackTactics => "Pack Tactics",
            CreatureTrait::UndeadFortitude => "Undead Fortitude",
        };
        write!(formatter, "{name}")
    }
}
