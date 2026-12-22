use crate::actions::SpecialActionDefinition;
use crate::combatants::CombatantID;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedSpecialAction {
    pub special_action: SpecialActionDefinition,
    pub target_ids: Vec<CombatantID>,
}
