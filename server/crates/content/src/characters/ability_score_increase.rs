use rules::combatants::Ability;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AbilityScoreIncrease {
    pub ability: Ability,
    pub amount: u32,
}
