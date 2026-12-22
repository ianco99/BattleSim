use rules::combatants::CombatantID;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::accounts::UserID;
use crate::characters::CharacterID;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ClaimSubject {
    Combatant { combatant_id: CombatantID },
    Character { character_id: CharacterID },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ClaimRequest {
    pub claim_id: u32,
    pub user_id: UserID,
    pub subject: ClaimSubject,
    pub subject_name: String,
}
