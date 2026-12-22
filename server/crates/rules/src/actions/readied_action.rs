use serde::{Deserialize, Serialize};

use crate::actions::ReadiedResponse;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadiedAction {
    pub trigger: String,
    pub response: ReadiedResponse,
}
