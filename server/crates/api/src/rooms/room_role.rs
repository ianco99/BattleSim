use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum RoomRole {
    DungeonMaster,
    Player,
    Spectator,
}

#[derive(Debug, Error)]
#[error("There is no room role called {text}")]
pub struct UnknownRoomRole {
    text: String,
}

impl RoomRole {
    const DUNGEON_MASTER_ID: &'static str = "dungeon_master";
    const PLAYER_ID: &'static str = "player";
    const SPECTATOR_ID: &'static str = "spectator";

    pub fn id(&self) -> &'static str {
        match self {
            RoomRole::DungeonMaster => RoomRole::DUNGEON_MASTER_ID,
            RoomRole::Player => RoomRole::PLAYER_ID,
            RoomRole::Spectator => RoomRole::SPECTATOR_ID,
        }
    }
}

impl FromStr for RoomRole {
    type Err = UnknownRoomRole;

    fn from_str(text: &str) -> Result<RoomRole, UnknownRoomRole> {
        match text {
            RoomRole::DUNGEON_MASTER_ID => Ok(RoomRole::DungeonMaster),
            RoomRole::PLAYER_ID => Ok(RoomRole::Player),
            RoomRole::SPECTATOR_ID => Ok(RoomRole::Spectator),
            _ => Err(UnknownRoomRole {
                text: text.to_string(),
            }),
        }
    }
}

impl fmt::Display for RoomRole {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.id())
    }
}
