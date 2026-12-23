use serde::{Deserialize, Serialize};

use crate::combat::{PendingAttack, PendingSpell};
use crate::combatants::CombatantID;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PendingAction {
    Attack(PendingAttack),
    Spell(Box<PendingSpell>),
}

impl PendingAction {
    pub fn actor_id(&self) -> CombatantID {
        match self {
            PendingAction::Attack(pending_attack) => pending_attack.attacker_id,
            PendingAction::Spell(pending_spell) => pending_spell.caster_id,
        }
    }
}
