use rules::actions::ActionAim;
use rules::areas::{AreaID, AreaPlacement};
use rules::battlefields::{AreaShape, Position};
use rules::combatants::CombatantID;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum PreviewRequest {
    Move {
        combatant_id: CombatantID,
        waypoints: Vec<Position>,
    },
    SpecialAction {
        combatant_id: CombatantID,
        special_action_index: usize,
        aim: ActionAim,
    },
    Spell {
        combatant_id: CombatantID,
        spell_index: usize,
        casting_level: u32,
        aim: ActionAim,
    },
    SpellRepeat {
        combatant_id: CombatantID,
        spell_index: usize,
        aim: ActionAim,
    },
    MoveArea {
        combatant_id: CombatantID,
        area_id: AreaID,
        aim: ActionAim,
    },
    Template {
        shape: AreaShape,
        placement: AreaPlacement,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Preview {
    pub target_ids: Vec<CombatantID>,
    pub movement_cost_in_feet: Option<u32>,
    pub problem: Option<String>,
}

impl PreviewRequest {
    pub fn combatant_id(&self) -> Option<CombatantID> {
        match self {
            PreviewRequest::Move { combatant_id, .. }
            | PreviewRequest::SpecialAction { combatant_id, .. }
            | PreviewRequest::Spell { combatant_id, .. }
            | PreviewRequest::SpellRepeat { combatant_id, .. }
            | PreviewRequest::MoveArea { combatant_id, .. } => Some(*combatant_id),
            PreviewRequest::Template { .. } => None,
        }
    }
}
