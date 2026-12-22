use serde::Deserialize;

use crate::actions::Recharge;
use crate::effects::Effect;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpecialActionDefinition {
    pub name: String,
    pub range_in_feet: u32,
    #[serde(default)]
    pub recharge: Option<Recharge>,
    pub effects: Vec<Effect>,
}
