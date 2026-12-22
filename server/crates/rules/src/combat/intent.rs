use crate::actions::ActionCost;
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
    Attack {
        attacker_id: CombatantID,
        target_id: CombatantID,
        attack_index: usize,
    },
    TakeOpportunityAttack {
        combatant_id: CombatantID,
        attack_index: usize,
    },
    DeclineReaction {
        combatant_id: CombatantID,
    },
    EndTurn {
        combatant_id: CombatantID,
    },
}
