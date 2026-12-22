use serde::{Deserialize, Serialize};

use crate::combat::PlannedSpell;
use crate::combatants::CombatantID;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingSpell {
    pub caster_id: CombatantID,
    pub spell_index: usize,
    pub planned_spell: PlannedSpell,
}
