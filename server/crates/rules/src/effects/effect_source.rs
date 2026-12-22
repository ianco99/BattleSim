use serde::{Deserialize, Serialize};

use crate::actions::ActionOption;
use crate::combatants::CombatantID;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EffectSource {
    pub combatant_id: CombatantID,
    pub action_option: ActionOption,
}

impl EffectSource {
    pub fn is_magical(&self) -> bool {
        self.action_option.is_spell()
    }
}
