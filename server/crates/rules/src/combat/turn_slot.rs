use serde::{Deserialize, Serialize};

use crate::combatants::CombatantID;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
pub struct TurnSlot {
    combatant_ids: Vec<CombatantID>,
}

impl TurnSlot {
    pub fn new(combatant_ids: Vec<CombatantID>) -> TurnSlot {
        TurnSlot { combatant_ids }
    }

    pub fn single(combatant_id: CombatantID) -> TurnSlot {
        TurnSlot::new(vec![combatant_id])
    }

    pub fn combatant_ids(&self) -> &[CombatantID] {
        &self.combatant_ids
    }

    pub fn contains(&self, combatant_id: CombatantID) -> bool {
        self.combatant_ids.contains(&combatant_id)
    }

    pub fn is_shared(&self) -> bool {
        self.combatant_ids.len() > 1
    }
}
