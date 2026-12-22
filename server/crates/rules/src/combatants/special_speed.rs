use serde::{Deserialize, Serialize};

use crate::combatants::MovementKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(deny_unknown_fields)]
pub struct SpecialSpeed {
    pub movement_kind: MovementKind,
    pub in_feet: u32,
}
