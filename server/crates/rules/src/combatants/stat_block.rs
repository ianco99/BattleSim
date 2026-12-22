use crate::actions::BasicAction;
use crate::attacks::AttackDefinition;
use crate::combatants::{AbilityScores, Skill};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatBlock {
    pub name: String,
    pub ability_scores: AbilityScores,
    pub proficiency_bonus: u32,
    pub skill_proficiencies: Vec<Skill>,
    pub armor_class: u32,
    pub maximum_hit_points: u32,
    pub speed_in_feet: u32,
    pub can_make_death_saving_throws: bool,
    pub bonus_action_options: Vec<BasicAction>,
    pub attacks: Vec<AttackDefinition>,
}
