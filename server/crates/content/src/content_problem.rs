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
    #[error("it has no hit points")]
    NoHitPoints,
    #[error("{dice} averages {dice_average} hit points, but the file says {written_average}")]
    HitPointAverageMismatch {
        dice: String,
        dice_average: i64,
        written_average: u32,
    },
    #[error("it has no attacks, special actions, spells or notes for the DM")]
    NothingToDo,
    #[error("the attack \"{attack_name}\" does nothing on a hit")]
    AttackWithoutEffects { attack_name: String },
    #[error("two attacks are called \"{attack_name}\"")]
    RepeatedAttackName { attack_name: String },
    #[error(
        "the Multiattack uses \"{option_name}\", which is not an attack, action or spell it has"
    )]
    UnknownOptionInMultiattack { option_name: String },
    #[error("a part of the Multiattack lists \"{option_name}\" more than once")]
    RepeatedOptionInMultiattack { option_name: String },
    #[error("the Multiattack has a part with nothing in it")]
    EmptyMultiattackPart,
    #[error("the special action \"{special_action_name}\" does nothing")]
    SpecialActionWithoutEffects { special_action_name: String },
    #[error("\"{name}\" has {recharge}, which a d6 cannot both fail and succeed")]
    ImpossibleRecharge { name: String, recharge: Recharge },
    #[error("\"{formula}\" is not a formula that can be calculated")]
    InvalidFormula { formula: String },
    #[error("{grant} is not something a feature can grant: {reason}")]
    InvalidGrant { grant: String, reason: String },
    #[error("level {level} is above the highest spell level")]
    SpellLevelTooHigh { level: u32 },
    #[error("it holds damage that was already rolled, which only the engine can create")]
    DamageAlreadyRolled,
    #[error("the spell does nothing")]
    SpellWithoutEffects,
    #[error("the spell targets no creatures")]
    SpellWithoutTargets,
    #[error("a range of {range} does not fit what the spell targets")]
    SpellRangeDoesNotFitItsTargets { range: SpellRange },
    #[error("a spell needs reaction triggers exactly when its casting time is a reaction")]
    ReactionTriggersDoNotFitCastingTime,
    #[error("the engine only knows reaction spells that target their caster")]
    ReactionSpellDoesNotTargetItsCaster,
    #[error("a spell needs lasting effects exactly when it has a duration")]
    SpellDurationDoesNotFitItsEffects,
    #[error("only a spell with an area can leave a lasting area")]
    LastingAreaWithoutArea,
    #[error("the lasting area does nothing")]
    LastingAreaDoesNothing,
    #[error("the lasting area does not fit the rest of the spell")]
    LastingAreaDoesNotFitItsSpell,
    #[error("the spell acts again on later turns, but that does not fit the rest of it")]
    RepeatDoesNotFitItsSpell,
    #[error("the spell needs a number of slot levels above 0 for each upgrade")]
    SpellNeverUpgrades,
    #[error("the later saving throws do not fit the rest of the spell")]
    LaterSavingThrowsDoNotFitTheSpell,
    #[error("the spell lasts no rounds")]
    SpellLastsNoRounds,
    #[error("the spell repeats a saving throw or ends early, but it does not last")]
    NothingLeftToEnd,
    #[error("it mentions the spell \"{spell_id}\", which does not exist")]
    UnknownSpell { spell_id: String },
}
