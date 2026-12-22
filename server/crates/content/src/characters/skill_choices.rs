use rules::combatants::Skill;
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkillChoices {
    pub count: u32,
    pub skills: Vec<Skill>,
}
