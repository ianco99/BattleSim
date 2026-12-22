use serde::{Deserialize, Serialize};

use crate::actions::ActionOption;
use crate::attacks::AttackRange;
use crate::effects::Effect;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreparedAttack {
    pub action_option: ActionOption,
    pub range: AttackRange,
    pub attack_bonus: i64,
    pub hit_effects: Vec<Effect>,
    pub miss_effects: Vec<Effect>,
}
