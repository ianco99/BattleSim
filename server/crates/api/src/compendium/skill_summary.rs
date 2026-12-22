use rules::combatants::{Ability, Skill};
use serde::Serialize;
use ts_rs::TS;

#[derive(Serialize, TS)]
#[ts(export)]
pub struct SkillSummary {
    pub skill: Skill,
    pub display_name: String,
    pub ability: Ability,
}

impl SkillSummary {
    pub fn create(skill: Skill) -> SkillSummary {
        SkillSummary {
            skill,
            display_name: skill.to_string(),
            ability: skill.ability(),
        }
    }
}
