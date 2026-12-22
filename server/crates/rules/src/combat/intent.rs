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
    },
    Attack {
        attacker_id: CombatantID,
        target_id: CombatantID,
        attack_index: usize,
    },
    EndTurn {
        combatant_id: CombatantID,
    },
}
