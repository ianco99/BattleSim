use crate::combatants::CombatantID;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpellSource {
    pub caster_id: CombatantID,
    pub spell_index: usize,
}
