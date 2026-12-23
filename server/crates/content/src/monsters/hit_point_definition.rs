use rules::dice::DiceExpression;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(deny_unknown_fields)]
pub struct HitPointDefinition {
    pub average: u32,
    #[serde(default)]
    pub dice: Option<DiceExpression>,
}
