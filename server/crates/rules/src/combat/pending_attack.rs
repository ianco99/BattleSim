use serde::{Deserialize, Serialize};

use crate::combat::PreparedAttack;
use crate::combatants::CombatantID;
use crate::dice::D20Roll;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingAttack {
    pub attacker_id: CombatantID,
    pub target_id: CombatantID,
    pub prepared_attack: PreparedAttack,
    pub attack_roll: D20Roll,
    pub attack_total: i64,
    pub later_target_ids: Vec<CombatantID>,
}
