use rules::combatants::{Ability, AbilityScores};
use serde::Deserialize;

use crate::ContentProblem;
use crate::characters::{CharacterNumbers, FeatureOptions, Formula, GrantTemplate};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeatureDefinition {
    pub id: String,
    pub display_name: String,
    #[serde(default = "FeatureDefinition::first_level")]
    pub level: u32,
    #[serde(default)]
    pub subclass_name: Option<String>,
    pub summary: String,
    #[serde(default)]
    pub grants: Vec<GrantTemplate>,
    #[serde(default)]
    pub options: Option<FeatureOptions>,
    #[serde(default)]
    pub manual_part: Option<String>,
}

impl FeatureDefinition {
    const SCORE_WHILE_CHECKING: u32 = 14;

    fn first_level() -> u32 {
        1
    }

    pub fn check_all(
        features: &[FeatureDefinition],
        spellcasting_ability: Option<Ability>,
    ) -> Result<(), ContentProblem> {
        for feature in features {
            for level in feature.level..=CharacterNumbers::HIGHEST_LEVEL {
                feature.check_at(&CharacterNumbers {
                    level,
                    ability_scores: FeatureDefinition::ability_scores_while_checking(),
                    spellcasting_ability,
                })?;
            }
        }
        Ok(())
    }

    fn check_at(&self, numbers: &CharacterNumbers) -> Result<(), ContentProblem> {
        for grant in &self.grants {
            grant.resolve(numbers)?;
        }
        if let Some(options) = &self.options {
            Formula::evaluate(&options.count_formula, numbers)?;
            for choice in &options.choices {
                for grant in &choice.grants {
                    grant.resolve(numbers)?;
                }
            }
        }
        Ok(())
    }

    fn ability_scores_while_checking() -> AbilityScores {
        AbilityScores {
            strength: FeatureDefinition::SCORE_WHILE_CHECKING,
            dexterity: FeatureDefinition::SCORE_WHILE_CHECKING,
            constitution: FeatureDefinition::SCORE_WHILE_CHECKING,
            intelligence: FeatureDefinition::SCORE_WHILE_CHECKING,
            wisdom: FeatureDefinition::SCORE_WHILE_CHECKING,
            charisma: FeatureDefinition::SCORE_WHILE_CHECKING,
        }
    }
}
