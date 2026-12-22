use rules::combatants::{Ability, AbilityScores};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CharacterNumbers {
    pub level: u32,
    pub ability_scores: AbilityScores,
    pub spellcasting_ability: Option<Ability>,
}

impl CharacterNumbers {
    pub const HIGHEST_LEVEL: u32 = 20;
    const LOWEST_PROFICIENCY_BONUS: u32 = 2;
    const LEVELS_PER_PROFICIENCY_BONUS: u32 = 4;

    pub fn proficiency_bonus(&self) -> u32 {
        CharacterNumbers::LOWEST_PROFICIENCY_BONUS
            + self.level.saturating_sub(1) / CharacterNumbers::LEVELS_PER_PROFICIENCY_BONUS
    }

    pub fn modifier(&self, ability: Ability) -> i64 {
        self.ability_scores.modifier(ability)
    }

    pub fn find(&self, name: &str) -> Option<i64> {
        match name {
            "level" => Some(i64::from(self.level)),
            "proficiency" => Some(i64::from(self.proficiency_bonus())),
            "spellcasting" => Some(match self.spellcasting_ability {
                Some(ability) => self.modifier(ability),
                None => 0,
            }),
            "strength" => Some(self.modifier(Ability::Strength)),
            "dexterity" => Some(self.modifier(Ability::Dexterity)),
            "constitution" => Some(self.modifier(Ability::Constitution)),
            "intelligence" => Some(self.modifier(Ability::Intelligence)),
            "wisdom" => Some(self.modifier(Ability::Wisdom)),
            "charisma" => Some(self.modifier(Ability::Charisma)),
            _ => None,
        }
    }
}
