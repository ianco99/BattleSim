use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AreaMoment {
    AreaAppears,
    AreaReachesCreature,
    CreatureEnters,
    TurnStarts,
    TurnEnds,
}

impl fmt::Display for AreaMoment {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let description: &str = match self {
            AreaMoment::AreaAppears => "at once",
            AreaMoment::AreaReachesCreature => "when it reaches a creature",
            AreaMoment::CreatureEnters => "when a creature enters",
            AreaMoment::TurnStarts => "when a turn starts inside",
            AreaMoment::TurnEnds => "when a turn ends inside",
        };
        formatter.write_str(description)
    }
}
