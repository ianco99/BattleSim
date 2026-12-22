use rules::dice::DiceExpression;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HitPointDefinition {
    pub average: u32,
    pub dice: DiceExpression,
}
