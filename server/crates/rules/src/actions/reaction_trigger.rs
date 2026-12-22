use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ReactionTrigger {
    HitByAttack,
    TargetedBySpell { spell_id: String },
    JudgedByHand,
}
