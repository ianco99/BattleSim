use serde::{Deserialize, Serialize};

use crate::actions::ReadiedResponse;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
pub struct ReadiedAction {
    pub trigger: String,
    pub response: ReadiedResponse,
}
