use serde::{Deserialize, Serialize};

use crate::combatants::{Ability, AbilityScores};
use crate::spells::{Spell, SpellSlots};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spellcasting {
    pub ability: Ability,
    pub caster_level: u32,
    pub spell_slots: SpellSlots,
    pub spells: Vec<Spell>,
}

impl Spellcasting {
    const BASE_DIFFICULTY_CLASS: i64 = 8;

    pub fn modifier(&self, ability_scores: &AbilityScores) -> i64 {
        ability_scores.modifier(self.ability)
    }

    pub fn attack_bonus(&self, ability_scores: &AbilityScores, proficiency_bonus: u32) -> i64 {
        self.modifier(ability_scores) + i64::from(proficiency_bonus)
    }

    pub fn difficulty_class(&self, ability_scores: &AbilityScores, proficiency_bonus: u32) -> u32 {
        let difficulty_class: i64 = Spellcasting::BASE_DIFFICULTY_CLASS
            + self.attack_bonus(ability_scores, proficiency_bonus);
        u32::try_from(difficulty_class).unwrap_or(0)
    }
}
