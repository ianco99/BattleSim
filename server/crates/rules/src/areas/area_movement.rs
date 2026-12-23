use serde::{Deserialize, Serialize};

use crate::actions::ActionCost;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(deny_unknown_fields)]
pub struct AreaMovement {
    #[serde(default)]
    pub cost: Option<ActionCost>,
    pub distance_in_feet: u32,
}
