use crate::combatants::CombatantID;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TurnState {
    combatant_id: CombatantID,
    has_used_action: bool,
}

impl TurnState {
    pub(crate) fn new(combatant_id: CombatantID) -> TurnState {
        TurnState {
            combatant_id,
            has_used_action: false,
        }
    }

    pub fn combatant_id(&self) -> CombatantID {
        self.combatant_id
    }

    pub fn has_used_action(&self) -> bool {
        self.has_used_action
    }

    pub(crate) fn mark_action_used(&mut self) {
        self.has_used_action = true;
    }
}
