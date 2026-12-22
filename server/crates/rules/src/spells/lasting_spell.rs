use crate::combatants::SavingThrow;
use crate::spells::{LastingEffect, SpellDuration, SpellEndTrigger};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LastingSpell {
    pub spell_index: usize,
    pub spell_id: String,
    pub duration: SpellDuration,
    pub effects: Vec<LastingEffect>,
    pub repeated_saving_throw: Option<SavingThrow>,
    pub end_triggers: Vec<SpellEndTrigger>,
}
