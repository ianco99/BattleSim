use crate::combat::{PendingAttack, PendingSpell};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PendingAction {
    Attack(PendingAttack),
    Spell(PendingSpell),
}
