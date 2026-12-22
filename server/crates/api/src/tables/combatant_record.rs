use content::characters::CharacterFeature;
use content::monsters::MonsterDefinition;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::tables::CombatantController;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CombatantFeature {
    pub name: String,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CombatantRecord {
    pub controller: CombatantController,
    pub is_concealed: bool,
    pub features: Vec<CombatantFeature>,
}

impl CombatantFeature {
    pub fn of_monster(monster: &MonsterDefinition) -> Vec<CombatantFeature> {
        let mut features: Vec<CombatantFeature> = Vec::new();
        for manual_feature in &monster.manual_features {
            features.push(CombatantFeature {
                name: manual_feature.display_name.clone(),
                text: manual_feature.summary.clone(),
            });
        }
        features
    }

    pub fn of_character(character_features: &[CharacterFeature]) -> Vec<CombatantFeature> {
        let mut features: Vec<CombatantFeature> = Vec::new();
        for character_feature in character_features {
            let text: Option<String> = if character_feature.is_run_by_hand {
                Some(character_feature.summary.clone())
            } else {
                character_feature.manual_part.clone()
            };
            if let Some(text) = text {
                features.push(CombatantFeature {
                    name: character_feature.display_name.clone(),
                    text,
                });
            }
        }
        features
    }
}
