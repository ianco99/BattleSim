use rules::rulesets::Edition;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::rooms::{RoomID, RoomRole};

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct RoomDraft {
    pub name: String,
    pub edition: Edition,
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct JoinRequest {
    pub invite_code: String,
    pub is_spectator: bool,
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(export)]
pub struct RoomSummary {
    pub id: RoomID,
    pub name: String,
    pub edition: Edition,
    pub role: RoomRole,
    pub dungeon_master_name: String,
    pub member_count: i64,
}

#[derive(Clone, Debug)]
pub struct RoomInformation {
    pub id: RoomID,
    pub name: String,
    pub edition: Edition,
    pub invite_code: String,
}
