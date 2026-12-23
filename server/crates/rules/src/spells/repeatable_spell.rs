use serde::{Deserialize, Serialize};

use crate::combatants::CombatantID;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(deny_unknown_fields)]
pub struct RepeatableSpell {
    pub casting_level: u32,
    pub first_round: u32,
    pub last_target_ids: Vec<CombatantID>,
}
