use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use crate::combatants::CombatantID;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InitiativeEntry {
    pub combatant_id: CombatantID,
    pub total: i64,
    pub initiative_bonus: i64,
}

impl InitiativeEntry {
    pub fn compare_turn_order(&self, other: &InitiativeEntry) -> Ordering {
        other
            .total
            .cmp(&self.total)
            .then(other.initiative_bonus.cmp(&self.initiative_bonus))
            .then(self.combatant_id.cmp(&other.combatant_id))
    }
}
