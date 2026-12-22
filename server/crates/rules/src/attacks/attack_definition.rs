use serde::Deserialize;

use crate::actions::Recharge;
use crate::attacks::{AttackBonus, AttackRange};
use crate::effects::Effect;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttackDefinition {
    pub name: String,
    pub range: AttackRange,
    pub attack_bonus: AttackBonus,
    #[serde(default)]
    pub recharge: Option<Recharge>,
    pub hit_effects: Vec<Effect>,
}
