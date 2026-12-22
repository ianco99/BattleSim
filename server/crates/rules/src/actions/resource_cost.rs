use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceCost {
    pub resource: String,
    #[serde(default = "ResourceCost::one")]
    pub amount: u32,
}

impl ResourceCost {
    fn one() -> u32 {
        1
    }
}
