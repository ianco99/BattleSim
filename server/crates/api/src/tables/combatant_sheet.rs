use rules::combatants::CombatantID;
use serde::Serialize;
use ts_rs::TS;

use crate::sheets::StatBlockSheet;
use crate::tables::CombatantFeature;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct CombatantSheet {
    pub combatant_id: CombatantID,
    pub stat_block: StatBlockSheet,
    pub features: Vec<CombatantFeature>,
}
