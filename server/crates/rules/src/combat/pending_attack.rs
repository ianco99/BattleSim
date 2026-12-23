use serde::{Deserialize, Serialize};

use crate::attacks::AttackOutcome;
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
    pub parry_bonus: u32,
    pub later_target_ids: Vec<CombatantID>,
}

impl PendingAttack {
    pub fn would_miss_against(&self, armor_class: u32) -> bool {
        AttackOutcome::from_attack_roll(
            self.attack_roll,
            self.attack_total,
            armor_class,
            AttackOutcome::USUAL_LOWEST_CRITICAL_ROLL,
        ) == AttackOutcome::Miss
    }
}
