use crate::actions::{ActionCost, ReadiedAction};
use crate::battlefields::Position;
use crate::combatants::CombatantID;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Intent {
    Move {
        combatant_id: CombatantID,
        waypoints: Vec<Position>,
    },
    Dash {
        combatant_id: CombatantID,
        action_cost: ActionCost,
    },
    Disengage {
        combatant_id: CombatantID,
        action_cost: ActionCost,
    },
    Dodge {
        combatant_id: CombatantID,
        action_cost: ActionCost,
    },
    Help {
        combatant_id: CombatantID,
        target_id: CombatantID,
        action_cost: ActionCost,
    },
    Hide {
        combatant_id: CombatantID,
        action_cost: ActionCost,
    },
    Ready {
        combatant_id: CombatantID,
        readied_action: ReadiedAction,
    },
    DropProne {
        combatant_id: CombatantID,
    },
    StandUp {
        combatant_id: CombatantID,
    },
    Attack {
        attacker_id: CombatantID,
        target_id: CombatantID,
        attack_index: usize,
    },
    TakeOpportunityAttack {
        combatant_id: CombatantID,
        attack_index: usize,
    },
    TakeReadiedAttack {
        combatant_id: CombatantID,
        target_id: CombatantID,
    },
    TakeReadiedMove {
        combatant_id: CombatantID,
        waypoints: Vec<Position>,
    },
    DeclineReaction {
        combatant_id: CombatantID,
    },
    EndTurn {
        combatant_id: CombatantID,
    },
}
