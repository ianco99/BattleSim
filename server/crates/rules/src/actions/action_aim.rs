use serde::{Deserialize, Serialize};

use crate::battlefields::Position;
use crate::combatants::CombatantID;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum ActionAim {
    Oneself,
    Creatures { target_ids: Vec<CombatantID> },
    Point { center: Position },
    Direction { toward: Position },
    Space { position: Position },
    Wall { start: Position, toward: Position },
}
