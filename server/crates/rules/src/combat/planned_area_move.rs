use crate::areas::AreaPlacement;
use crate::combatants::CombatantID;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedAreaMove {
    pub placement: AreaPlacement,
    pub target_ids: Vec<CombatantID>,
}
