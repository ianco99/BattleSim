use rules::actions::Recharge;
use rules::combatants::Ability;
use rules::spells::SpellRange;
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
    #[error("two attacks are called \"{attack_name}\"")]
    RepeatedAttackName { attack_name: String },
    #[error("the Multiattack uses \"{attack_name}\", which is not one of its attacks")]
    UnknownAttackInMultiattack { attack_name: String },
    #[error("the Multiattack lists \"{attack_name}\" more than once")]
    RepeatedAttackInMultiattack { attack_name: String },
    #[error("the Multiattack has a part with no attacks in it")]
    EmptyMultiattackPart,
    #[error("the special action \"{special_action_name}\" does nothing")]
    SpecialActionWithoutEffects { special_action_name: String },
    #[error("\"{name}\" has {recharge}, which a d6 cannot both fail and succeed")]
    ImpossibleRecharge { name: String, recharge: Recharge },
    #[error("level {level} is above the highest spell level")]
    SpellLevelTooHigh { level: u32 },
    #[error("the spell does nothing")]
    SpellWithoutEffects,
    #[error("the spell targets no creatures")]
    SpellWithoutTargets,
    #[error("a range of {range} does not fit what the spell targets")]
    SpellRangeDoesNotFitItsTargets { range: SpellRange },
}
