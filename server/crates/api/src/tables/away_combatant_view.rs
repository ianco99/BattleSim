use rules::combatants::{CombatantID, SideID};
use serde::Serialize;
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct AwayCombatantView {
    pub id: CombatantID,
    pub name: String,
    pub side_id: SideID,
    pub scene_name: Option<String>,
}
