use rules::combatants::Ability;
use serde::Deserialize;

use crate::characters::{ClassSpellcasting, FeatureDefinition, SkillChoices};
use crate::equipment::{ArmorCategory, WeaponCategory};
use crate::{ContentEntry, ContentProblem};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClassDefinition {
    pub id: String,
    pub display_name: String,
    pub subclass_name: String,
    pub hit_die: u32,
    pub saving_throw_proficiencies: Vec<Ability>,
    pub skill_choices: SkillChoices,
    pub armor_training: Vec<ArmorCategory>,
    pub weapon_training: Vec<WeaponCategory>,
    #[serde(default)]
    pub trained_weapon_ids: Vec<String>,
    #[serde(default)]
    pub weapon_mastery_formula: Option<String>,
    #[serde(default)]
    pub spellcasting: Option<ClassSpellcasting>,
    pub features: Vec<FeatureDefinition>,
}

impl ClassDefinition {
    pub fn average_hit_die(&self) -> u32 {
        self.hit_die / 2 + 1
    }
}

impl ContentEntry for ClassDefinition {
    const FOLDER_NAME: &'static str = "classes";

    fn id(&self) -> &str {
        &self.id
    }

    fn check(&self) -> Result<(), ContentProblem> {
        if self.display_name.trim().is_empty() {
            return Err(ContentProblem::EmptyDisplayName);
        }
        FeatureDefinition::check_all(&self.features, self.spellcasting_ability())
    }
}

impl ClassDefinition {
    pub fn spellcasting_ability(&self) -> Option<Ability> {
        self.spellcasting
            .as_ref()
            .map(|spellcasting: &ClassSpellcasting| spellcasting.ability)
    }
}
