use serde::{Deserialize, Serialize};

use crate::actions::ResourceCost;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InnateCasting {
    pub spell_id: String,
    pub casting_level: u32,
    pub resource_cost: Option<ResourceCost>,
}
