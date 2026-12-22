use rules::combatants::{AbilityScores, Skill};
use serde::{Deserialize, Serialize};

use crate::characters::AbilityScoreIncrease;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(deny_unknown_fields)]
pub struct CharacterChoices {
    pub name: String,
    pub species_id: String,
    pub class_id: String,
    #[serde(default)]
    pub background_id: Option<String>,
    pub level: u32,
    pub base_ability_scores: AbilityScores,
    #[serde(default)]
    pub ability_score_increases: Vec<AbilityScoreIncrease>,
    #[serde(default)]
    pub skills: Vec<Skill>,
    #[serde(default)]
    pub expert_skills: Vec<Skill>,
    #[serde(default)]
    pub option_ids: Vec<String>,
    #[serde(default)]
    pub weapon_ids: Vec<String>,
    #[serde(default)]
    pub mastered_weapon_ids: Vec<String>,
    #[serde(default)]
    pub armor_id: Option<String>,
    #[serde(default)]
    pub has_shield: bool,
    #[serde(default)]
    pub spell_ids: Vec<String>,
    #[serde(default)]
    pub maximum_hit_points: Option<u32>,
}
