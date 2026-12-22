use serde::{Deserialize, Serialize};

use crate::battlefields::Position;
use crate::combatants::CombatantID;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionAim {
    Oneself,
    Creatures { target_ids: Vec<CombatantID> },
    Point { center: Position },
    Direction { toward: Position },
}
