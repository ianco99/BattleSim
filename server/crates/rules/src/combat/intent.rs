use crate::combatants::CombatantID;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    Attack {
        attacker_id: CombatantID,
        target_id: CombatantID,
        attack_index: usize,
    },
    EndTurn {
        combatant_id: CombatantID,
    },
}
