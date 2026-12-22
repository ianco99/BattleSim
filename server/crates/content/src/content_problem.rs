use rules::combatants::Ability;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ContentProblem {
    #[error("the id \"{id}\" does not match the file name")]
    IdDoesNotMatchFileName { id: String },
    #[error("the display name is empty")]
    EmptyDisplayName,
    #[error("{ability} is {score}, outside 1 to 30")]
    AbilityScoreOutOfRange { ability: Ability, score: u32 },
    #[error("{dice} averages {dice_average} hit points, but the file says {written_average}")]
    HitPointAverageMismatch {
        dice: String,
        dice_average: i64,
        written_average: u32,
    },
    #[error("it has no attacks")]
    NoAttacks,
    #[error("the attack \"{attack_name}\" does nothing on a hit")]
    AttackWithoutEffects { attack_name: String },
}
