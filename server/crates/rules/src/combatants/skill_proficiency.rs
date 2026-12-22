use serde::{Deserialize, Serialize};

use crate::combatants::Skill;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkillProficiency {
    pub skill: Skill,
    #[serde(default)]
    pub is_expert: bool,
}

impl SkillProficiency {
    const EXPERTISE_MULTIPLIER: u32 = 2;

    pub fn bonus(&self, proficiency_bonus: u32) -> u32 {
        if self.is_expert {
            return proficiency_bonus * SkillProficiency::EXPERTISE_MULTIPLIER;
        }
        proficiency_bonus
    }
}
