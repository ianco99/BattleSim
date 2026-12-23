use thiserror::Error;

use crate::actions::{ActionOption, BasicAction};
use crate::areas::AreaID;
use crate::attacks::AttackRange;
use crate::battlefields::{Position, PositionError};
use crate::combatants::{CombatantID, CreatureTrait, CreatureType};
use crate::conditions::Condition;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum RuleViolation {
    #[error("The battle has already started")]
    BattleAlreadyStarted,
    #[error("The battle has not started yet")]
    BattleNotStarted,
    #[error("The battle is over")]
    BattleIsOver,
    #[error("A battle needs combatants on at least two sides")]
    NotEnoughSides,
    #[error("No one was chosen")]
    NoOneChosen,
    #[error("Combatant {combatant_id} is not away")]
    NotAway { combatant_id: CombatantID },
    #[error("Combatant {combatant_id} can only do that as part of a turn or as a reaction")]
    OnlyInTurn { combatant_id: CombatantID },
    #[error("A hit point maximum has to be at least 1")]
    NoMaximumHitPoints,
    #[error("A name needs 1 to {longest_name} letters")]
    UnusableName { longest_name: usize },
    #[error("At most {maximum_count} dice can be rolled at once")]
    TooManyDice { maximum_count: u32 },
    #[error("Combatant {combatant_id} does not exist")]
    UnknownCombatant { combatant_id: CombatantID },
    #[error("It is not combatant {combatant_id}'s turn")]
    NotThisCombatantsTurn { combatant_id: CombatantID },
    #[error("Combatant {combatant_id} has already used its action this turn")]
    ActionAlreadyUsed { combatant_id: CombatantID },
    #[error("Combatant {combatant_id} has no use of attack {attack_index} left in its Multiattack")]
    NotLeftInMultiattack {
        combatant_id: CombatantID,
        attack_index: usize,
    },
    #[error("Combatant {combatant_id} has already used its bonus action this turn")]
    BonusActionAlreadyUsed { combatant_id: CombatantID },
    #[error("Combatant {combatant_id} cannot {basic_action} as a bonus action")]
    NotABonusAction {
        combatant_id: CombatantID,
        basic_action: BasicAction,
    },
    #[error("The battle is waiting for combatant {reactor_id} to take or decline a reaction")]
    WaitingForReaction { reactor_id: CombatantID },
    #[error("Combatant {combatant_id} has no reaction to take or decline")]
    NoReactionOffered { combatant_id: CombatantID },
    #[error(
        "Combatant {combatant_id} cannot make an opportunity attack with attack {attack_index}"
    )]
    AttackNotOffered {
        combatant_id: CombatantID,
        attack_index: usize,
    },
    #[error("Combatant {combatant_id} has no attack {attack_index}")]
    UnknownAttack {
        combatant_id: CombatantID,
        attack_index: usize,
    },
    #[error("Combatant {combatant_id} has no special action {special_action_index}")]
    UnknownSpecialAction {
        combatant_id: CombatantID,
        special_action_index: usize,
    },
    #[error("Combatant {combatant_id} has not recharged {action_option} yet")]
    NotRechargedYet {
        combatant_id: CombatantID,
        action_option: ActionOption,
    },
    #[error("Combatant {combatant_id} has no spell {spell_index}")]
    UnknownSpell {
        combatant_id: CombatantID,
        spell_index: usize,
    },
    #[error("A level {spell_level} spell cannot be cast at level {casting_level}")]
    WrongCastingLevel {
        spell_level: u32,
        casting_level: u32,
    },
    #[error("Combatant {combatant_id} has no level {slot_level} spell slot left")]
    NoSpellSlotLeft {
        combatant_id: CombatantID,
        slot_level: u32,
    },
    #[error(
        "Combatant {combatant_id} cannot cast spell {spell_index} after what it cast this turn"
    )]
    SpellNotAllowedThisTurn {
        combatant_id: CombatantID,
        spell_index: usize,
    },
    #[error("The {action_option} of combatant {combatant_id} is not aimed that way")]
    WrongAim {
        combatant_id: CombatantID,
        action_option: ActionOption,
    },
    #[error("Combatant {combatant_id} needs {needed_count} {resource} and has {remaining_count}")]
    NotEnoughOfResource {
        combatant_id: CombatantID,
        resource: String,
        needed_count: u32,
        remaining_count: u32,
    },
    #[error("Combatant {combatant_id} has to attack first this turn")]
    HasNotAttackedYet { combatant_id: CombatantID },
    #[error("Combatant {combatant_id} can only do that outside its own turn")]
    OnlyOutsideOwnTurn { combatant_id: CombatantID },
    #[error("Combatant {combatant_id} cannot act")]
    CannotAct { combatant_id: CombatantID },
    #[error("Spell {spell_index} of combatant {combatant_id} can only be cast as a reaction")]
    OnlyCastAsReaction {
        combatant_id: CombatantID,
        spell_index: usize,
    },
    #[error("Spell {spell_index} of combatant {combatant_id} takes longer than a turn to cast")]
    TakesTooLongToCast {
        combatant_id: CombatantID,
        spell_index: usize,
    },
    #[error("Combatant {combatant_id} has no reaction left")]
    NoReactionLeft { combatant_id: CombatantID },
    #[error("Combatant {combatant_id} cannot react with spell {spell_index}")]
    SpellNotOffered {
        combatant_id: CombatantID,
        spell_index: usize,
    },
    #[error("Combatant {combatant_id} is not concentrating on a spell")]
    NotConcentrating { combatant_id: CombatantID },
    #[error("This needs {minimum_count} to {maximum_count} targets but was given {given_count}")]
    WrongTargetCount {
        minimum_count: u32,
        maximum_count: u32,
        given_count: u32,
    },
    #[error("This cannot target combatant {target_id} more than once")]
    RepeatedTarget { target_id: CombatantID },
    #[error("This only works on a {creature_type:?}, and combatant {target_id} is not one")]
    WrongCreatureType {
        target_id: CombatantID,
        creature_type: CreatureType,
    },
    #[error("The point {point} is {distance_in_feet} ft away, beyond {range_in_feet} ft")]
    PointBeyondRange {
        point: Position,
        distance_in_feet: u32,
        range_in_feet: u32,
    },
    #[error("Combatant {combatant_id} has to aim away from its own space")]
    AimedAtOwnSpace { combatant_id: CombatantID },
    #[error("A wall needs to be aimed away from where it starts, at {start}")]
    WallWithoutDirection { start: Position },
    #[error("There is no lasting area {area_id}")]
    UnknownArea { area_id: AreaID },
    #[error("Lasting area {area_id} does not belong to combatant {combatant_id}")]
    NotTheirArea {
        combatant_id: CombatantID,
        area_id: AreaID,
    },
    #[error("Lasting area {area_id} cannot be moved")]
    AreaCannotMove { area_id: AreaID },
    #[error("Lasting area {area_id} was already moved this turn")]
    AreaAlreadyMoved { area_id: AreaID },
    #[error(
        "Lasting area {area_id} would move {distance_in_feet} ft, and it can move {maximum_distance_in_feet} ft"
    )]
    AreaMovedTooFar {
        area_id: AreaID,
        distance_in_feet: u32,
        maximum_distance_in_feet: u32,
    },
    #[error("Combatant {combatant_id} cannot say the words of spell {spell_index} here")]
    CannotSpeakSpell {
        combatant_id: CombatantID,
        spell_index: usize,
    },
    #[error("Combatant {combatant_id} does not have {creature_trait}")]
    MissingTrait {
        combatant_id: CombatantID,
        creature_trait: CreatureTrait,
    },
    #[error(transparent)]
    InvalidPosition(#[from] PositionError),
    #[error("The space at {position} is taken by combatant {occupant_id}")]
    SpaceIsOccupied {
        position: Position,
        occupant_id: CombatantID,
    },
    #[error("Combatant {combatant_id} was given a path that goes nowhere")]
    PathGoesNowhere { combatant_id: CombatantID },
    #[error("Combatant {blocker_id} blocks the way at {position}")]
    MovementBlocked {
        blocker_id: CombatantID,
        position: Position,
    },
    #[error(
        "Combatant {combatant_id} needs {movement_cost_in_feet} ft of movement but has {remaining_movement_in_feet} ft left"
    )]
    NotEnoughMovement {
        combatant_id: CombatantID,
        movement_cost_in_feet: u32,
        remaining_movement_in_feet: u32,
    },
    #[error("Combatant {target_id} is {distance_in_feet} ft away, beyond {attack_range}")]
    TargetOutOfRange {
        target_id: CombatantID,
        distance_in_feet: u32,
        attack_range: AttackRange,
    },
    #[error("Combatant {target_id} is {distance_in_feet} ft away, beyond {range_in_feet} ft")]
    TargetBeyondRange {
        target_id: CombatantID,
        distance_in_feet: u32,
        range_in_feet: u32,
    },
    #[error("Combatant {combatant_id} cannot see combatant {target_id}")]
    CannotSeeTarget {
        combatant_id: CombatantID,
        target_id: CombatantID,
    },
    #[error("Combatant {combatant_id} has to move toward combatant {target_id}")]
    NotApproachingTarget {
        combatant_id: CombatantID,
        target_id: CombatantID,
    },
    #[error("Combatant {target_id} is dead")]
    TargetIsDead { target_id: CombatantID },
    #[error("Combatant {target_id} is not dying")]
    TargetIsNotDying { target_id: CombatantID },
    #[error("Combatant {combatant_id} is dead and cannot regain hit points")]
    CannotHealTheDead { combatant_id: CombatantID },
    #[error("The turn order has a slot with no combatants")]
    TurnOrderHasEmptySlot,
    #[error("The turn order lists combatant {combatant_id} more than once")]
    TurnOrderRepeatsCombatant { combatant_id: CombatantID },
    #[error("The turn order leaves out combatant {combatant_id}")]
    TurnOrderMissesCombatant { combatant_id: CombatantID },
    #[error("Combatant {combatant_id} is incapacitated")]
    Incapacitated { combatant_id: CombatantID },
    #[error("Combatant {combatant_id} has a speed of 0 ft")]
    CannotMove { combatant_id: CombatantID },
    #[error("Combatant {combatant_id} is too frightened to move closer to combatant {source_id}")]
    TooFrightenedToApproach {
        combatant_id: CombatantID,
        source_id: CombatantID,
    },
    #[error("Combatant {combatant_id} is charmed and cannot attack combatant {charmer_id}")]
    CharmedByTarget {
        combatant_id: CombatantID,
        charmer_id: CombatantID,
    },
    #[error("Combatant {combatant_id} is already {condition}")]
    AlreadyHasCondition {
        combatant_id: CombatantID,
        condition: Condition,
    },
    #[error("Combatant {combatant_id} is not {condition}")]
    DoesNotHaveCondition {
        combatant_id: CombatantID,
        condition: Condition,
    },
    #[error("Combatant {combatant_id} is not under that effect")]
    NotUnderEffect { combatant_id: CombatantID },
    #[error("Combatant {combatant_id} has no spell {spell_index} that can act again")]
    NoSpellToRepeat {
        combatant_id: CombatantID,
        spell_index: usize,
    },
    #[error("Spell {spell_index} of combatant {combatant_id} can act again from round {round} on")]
    SpellRepeatsLater {
        combatant_id: CombatantID,
        spell_index: usize,
        round: u32,
    },
    #[error("The spell only acts again on the creatures it was cast on, not on {target_id}")]
    NotAnEarlierTarget { target_id: CombatantID },
    #[error("The spell cannot move on while combatant {target_id} is standing")]
    EarlierTargetStanding { target_id: CombatantID },
    #[error("Combatant {combatant_id} cannot break free from being {condition} with a check")]
    NoEscapeCheck {
        combatant_id: CombatantID,
        condition: Condition,
    },
    #[error("Nothing that can be attacked keeps combatant {combatant_id} {condition}")]
    NoBindingToAttack {
        combatant_id: CombatantID,
        condition: Condition,
    },
    #[error("Combatant {combatant_id} cannot be {condition}")]
    ImmuneToCondition {
        combatant_id: CombatantID,
        condition: Condition,
    },
    #[error("Combatant {combatant_id} stays unconscious until it regains hit points")]
    StillAtZeroHitPoints { combatant_id: CombatantID },
    #[error("Combatant {combatant_id} cannot be exhausted")]
    ImmuneToExhaustion { combatant_id: CombatantID },
    #[error("Exhaustion level {exhaustion_level} is above the deadly level")]
    ExhaustionLevelTooHigh { exhaustion_level: u32 },
    #[error("Combatant {target_id} is not an enemy of combatant {combatant_id}")]
    TargetIsNotAnEnemy {
        combatant_id: CombatantID,
        target_id: CombatantID,
    },
    #[error("Combatant {target_id} is {distance_in_feet} ft away, too far to help against")]
    TargetTooFarToHelpAgainst {
        target_id: CombatantID,
        distance_in_feet: u32,
    },
    #[error("Combatant {combatant_id} cannot hide in view of combatant {observer_id}")]
    InPlainSight {
        combatant_id: CombatantID,
        observer_id: CombatantID,
    },
    #[error("Combatant {combatant_id} is not hiding")]
    NotHiding { combatant_id: CombatantID },
    #[error("Combatant {combatant_id} has not readied an action")]
    NothingReadied { combatant_id: CombatantID },
    #[error("Combatant {combatant_id} readied a different action")]
    DifferentActionReadied { combatant_id: CombatantID },
    #[error("Combatant {combatant_id} cannot take a reaction right now")]
    ReactionUnavailable { combatant_id: CombatantID },
    #[error("Combatant {combatant_id} cannot do that to itself")]
    CannotTargetItself { combatant_id: CombatantID },
    #[error("Combatant {target_id} is too large for combatant {combatant_id} to grapple or shove")]
    TargetTooLargeForManeuver {
        combatant_id: CombatantID,
        target_id: CombatantID,
    },
    #[error("Combatant {combatant_id} does not have enough attacks left to replace")]
    NotEnoughAttacksToReplace { combatant_id: CombatantID },
    #[error("Combatant {combatant_id} is still taking its turn")]
    StillTakingItsTurn { combatant_id: CombatantID },
}
