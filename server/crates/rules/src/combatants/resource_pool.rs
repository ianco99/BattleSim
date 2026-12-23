use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(deny_unknown_fields)]
pub struct ResourcePool {
    pub name: String,
    pub maximum: u32,
    #[serde(default)]
    pub is_regained_each_turn: bool,
}
