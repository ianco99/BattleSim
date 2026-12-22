use crate::combat::PlannedSpell;
use crate::combatants::CombatantID;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingSpell {
    pub caster_id: CombatantID,
    pub spell_index: usize,
    pub planned_spell: PlannedSpell,
}
