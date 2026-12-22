use rules::combatants::Ability;
use serde::Deserialize;

use crate::characters::CharacterNumbers;
use crate::equipment::ArmorCategory;
use crate::{ContentEntry, ContentProblem};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArmorDefinition {
    pub id: String,
    pub display_name: String,
    pub category: ArmorCategory,
    pub base_armor_class: u32,
    #[serde(default)]
    pub minimum_strength: u32,
    #[serde(default)]
    pub has_stealth_disadvantage: bool,
}

impl ArmorDefinition {
    const HIGHEST_DEXTERITY_BONUS_IN_MEDIUM_ARMOR: i64 = 2;

    pub fn armor_class_for(&self, numbers: &CharacterNumbers) -> i64 {
        let dexterity_modifier: i64 = numbers.modifier(Ability::Dexterity);
        let dexterity_bonus: i64 = match self.category {
            ArmorCategory::Light => dexterity_modifier,
            ArmorCategory::Medium => {
                dexterity_modifier.min(ArmorDefinition::HIGHEST_DEXTERITY_BONUS_IN_MEDIUM_ARMOR)
            }
            ArmorCategory::Heavy | ArmorCategory::Shield => 0,
        };
        i64::from(self.base_armor_class) + dexterity_bonus
    }

    pub fn is_too_heavy_for(&self, numbers: &CharacterNumbers) -> bool {
        numbers.ability_scores.strength < self.minimum_strength
    }
}

impl ContentEntry for ArmorDefinition {
    const FOLDER_NAME: &'static str = "armors";

    fn id(&self) -> &str {
        &self.id
    }

    fn check(&self) -> Result<(), ContentProblem> {
        if self.display_name.trim().is_empty() {
            return Err(ContentProblem::EmptyDisplayName);
        }
        Ok(())
    }
}
