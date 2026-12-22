use serde::Serialize;
use ts_rs::TS;

use crate::accounts::UserID;
use crate::rooms::RoomRole;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct RoomMember {
    pub user_id: UserID,
    pub username: String,
    pub role: RoomRole,
}

impl RoomMember {
    pub fn is_dungeon_master(&self) -> bool {
        self.role == RoomRole::DungeonMaster
    }
}
