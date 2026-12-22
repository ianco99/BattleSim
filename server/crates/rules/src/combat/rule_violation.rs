use thiserror::Error;

use crate::actions::BasicAction;
use crate::attacks::AttackRange;
use crate::battlefields::{Position, PositionError};
use crate::combatants::CombatantID;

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
    #[error("Combatant {combatant_id} does not exist")]
    UnknownCombatant { combatant_id: CombatantID },
    #[error("It is not combatant {combatant_id}'s turn")]
    NotThisCombatantsTurn { combatant_id: CombatantID },
    #[error("Combatant {combatant_id} has already used its action this turn")]
    ActionAlreadyUsed { combatant_id: CombatantID },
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
    #[error("Combatant {target_id} is dead")]
    TargetIsDead { target_id: CombatantID },
    #[error("Combatant {combatant_id} is dead and cannot regain hit points")]
    CannotHealTheDead { combatant_id: CombatantID },
    #[error("The turn order has a slot with no combatants")]
    TurnOrderHasEmptySlot,
    #[error("The turn order lists combatant {combatant_id} more than once")]
    TurnOrderRepeatsCombatant { combatant_id: CombatantID },
    #[error("The turn order leaves out combatant {combatant_id}")]
    TurnOrderMissesCombatant { combatant_id: CombatantID },
}
