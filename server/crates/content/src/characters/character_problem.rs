use rules::combatants::{Ability, Skill};
use thiserror::Error;

use crate::ContentProblem;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CharacterProblem {
    #[error("The character needs a name")]
    NoName,
    #[error("Level {level} is outside 1 to 20")]
    LevelOutOfRange { level: u32 },
    #[error("There is no species \"{species_id}\"")]
    UnknownSpecies { species_id: String },
    #[error("There is no class \"{class_id}\"")]
    UnknownClass { class_id: String },
    #[error("There is no background \"{background_id}\"")]
    UnknownBackground { background_id: String },
    #[error("There is no weapon \"{weapon_id}\"")]
    UnknownWeapon { weapon_id: String },
    #[error("There is no armor \"{armor_id}\"")]
    UnknownArmor { armor_id: String },
    #[error("There is no spell \"{spell_id}\"")]
    UnknownSpell { spell_id: String },
    #[error("{ability} is {score}, outside {minimum} to {maximum}")]
    AbilityScoreOutOfRange {
        ability: Ability,
        score: u32,
        minimum: u32,
        maximum: u32,
    },
    #[error("{spent_points} ability score points were spent, but only {available_points} exist")]
    TooManyAbilityScorePoints {
        spent_points: u32,
        available_points: u32,
    },
    #[error("{chosen_count} skills were chosen, but only {allowed_count} can be")]
    TooManySkills {
        chosen_count: u32,
        allowed_count: u32,
    },
    #[error("{skill:?} cannot be chosen by this class")]
    SkillNotOffered { skill: Skill },
    #[error("{chosen_count} expert skills were chosen, but only {allowed_count} can be")]
    TooManyExpertSkills {
        chosen_count: u32,
        allowed_count: u32,
    },
    #[error("Expertise in {skill:?} needs proficiency in it first")]
    ExpertiseWithoutProficiency { skill: Skill },
    #[error("\"{feature_name}\" allows {allowed_count} options, and {chosen_count} were chosen")]
    TooManyOptions {
        feature_name: String,
        chosen_count: u32,
        allowed_count: u32,
    },
    #[error("The option \"{option_id}\" is not offered to this character")]
    OptionNotOffered { option_id: String },
    #[error("{chosen_count} weapons were mastered, but only {allowed_count} can be")]
    TooManyMasteredWeapons {
        chosen_count: u32,
        allowed_count: u32,
    },
    #[error("The character is not trained with \"{equipment_name}\"")]
    NotTrainedWith { equipment_name: String },
    #[error("\"{spell_name}\" is not a spell of this class")]
    SpellNotOnClassList { spell_name: String },
    #[error(
        "\"{spell_name}\" is level {spell_level}, above the highest slot of this character, \
         {highest_level}"
    )]
    SpellLevelTooHigh {
        spell_name: String,
        spell_level: u32,
        highest_level: u32,
    },
    #[error("{chosen_count} cantrips were chosen, but only {allowed_count} can be")]
    TooManyCantrips {
        chosen_count: u32,
        allowed_count: u32,
    },
    #[error("{chosen_count} spells were prepared, but only {allowed_count} can be")]
    TooManySpells {
        chosen_count: u32,
        allowed_count: u32,
    },
    #[error(transparent)]
    InvalidContent(#[from] ContentProblem),
}
