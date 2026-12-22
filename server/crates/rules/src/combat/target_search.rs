use crate::actions::{ActionOption, ActionTargeting};
use crate::combatants::CombatantID;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TargetSearch {
    pub combatant_id: CombatantID,
    pub action_option: ActionOption,
    pub targeting: ActionTargeting,
    pub maximum_count: u32,
    pub range_in_feet: u32,
    pub is_harmful: bool,
}
