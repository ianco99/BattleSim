use serde::{Deserialize, Serialize};

use crate::actions::Recharge;
use crate::attacks::{AttackBonus, AttackCost, AttackRange};
use crate::effects::Effect;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(deny_unknown_fields)]
pub struct AttackDefinition {
    pub name: String,
    pub range: AttackRange,
    pub attack_bonus: AttackBonus,
    #[serde(default)]
    pub recharge: Option<Recharge>,
    #[serde(default)]
    pub cost: AttackCost,
    #[serde(default)]
    pub is_finesse: bool,
    pub hit_effects: Vec<Effect>,
    #[serde(default)]
    pub miss_effects: Vec<Effect>,
}

impl AttackDefinition {
    pub fn can_sneak_attack(&self) -> bool {
        self.is_finesse || self.range.is_ranged()
    }
}
