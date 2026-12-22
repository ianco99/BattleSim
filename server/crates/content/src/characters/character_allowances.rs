use rules::combatants::Skill;
use serde::Serialize;

use crate::characters::OptionGroup;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
pub struct CharacterAllowances {
    pub ability_score_points: u32,
    pub ability_score_maximum: u32,
    pub granted_skills: Vec<Skill>,
    pub class_skills: Vec<Skill>,
    pub class_skill_count: u32,
    pub free_skill_count: u32,
    pub expertise_count: u32,
    pub option_groups: Vec<OptionGroup>,
    pub trained_weapon_ids: Vec<String>,
    pub trained_armor_ids: Vec<String>,
    pub can_use_shield: bool,
    pub mastered_weapon_count: u32,
    pub cantrip_count: u32,
    pub prepared_spell_count: u32,
    pub highest_spell_level: u32,
    pub offered_spell_ids: Vec<String>,
    pub always_prepared_spell_ids: Vec<String>,
}
