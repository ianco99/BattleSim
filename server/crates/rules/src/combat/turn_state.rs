use crate::combatants::CombatantID;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TurnState {
    combatant_id: CombatantID,
    has_used_action: bool,
    remaining_movement_in_feet: u32,
}

impl TurnState {
    pub(crate) fn new(combatant_id: CombatantID, movement_in_feet: u32) -> TurnState {
        TurnState {
            combatant_id,
            has_used_action: false,
            remaining_movement_in_feet: movement_in_feet,
        }
    }

    pub fn combatant_id(&self) -> CombatantID {
        self.combatant_id
    }

    pub fn has_used_action(&self) -> bool {
        self.has_used_action
    }

    pub fn remaining_movement_in_feet(&self) -> u32 {
        self.remaining_movement_in_feet
    }

    pub(crate) fn mark_action_used(&mut self) {
        self.has_used_action = true;
    }

    pub(crate) fn set_remaining_movement(&mut self, remaining_movement_in_feet: u32) {
        self.remaining_movement_in_feet = remaining_movement_in_feet;
    }
}
