use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::accounts::UserID;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CombatantController {
    #[default]
    DungeonMaster,
    Automatic,
    Player {
        user_id: UserID,
    },
}

impl CombatantController {
    pub fn is_player(&self) -> bool {
        matches!(self, CombatantController::Player { .. })
    }
}
