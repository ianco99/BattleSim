use thiserror::Error;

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
    #[error("Combatant {combatant_id} has no attack {attack_index}")]
    UnknownAttack {
        combatant_id: CombatantID,
        attack_index: usize,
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
