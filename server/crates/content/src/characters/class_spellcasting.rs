use rules::combatants::Ability;
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClassSpellcasting {
    pub ability: Ability,
    pub cantrips_formula: String,
    pub prepared_spells_formula: String,
    pub spell_slots_by_level: Vec<Vec<u32>>,
}

impl ClassSpellcasting {
    pub fn spell_slots_at(&self, level: u32) -> &[u32] {
        let mut spell_slots: &[u32] = &[];
        for (row_level, row) in (1..).zip(&self.spell_slots_by_level) {
            if row_level == level {
                spell_slots = row;
            }
        }
        spell_slots
    }

    pub fn highest_spell_level_at(&self, level: u32) -> u32 {
        let mut highest_spell_level: u32 = 0;
        for (slot_level, count) in (1..).zip(self.spell_slots_at(level)) {
            if *count > 0 {
                highest_spell_level = slot_level;
            }
        }
        highest_spell_level
    }
}
