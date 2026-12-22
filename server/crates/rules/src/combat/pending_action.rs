use serde::{Deserialize, Serialize};

use crate::combat::{PendingAttack, PendingSpell};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PendingAction {
    Attack(PendingAttack),
    Spell(PendingSpell),
}
