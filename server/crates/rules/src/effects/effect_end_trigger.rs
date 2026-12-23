use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EffectEndTrigger {
    GrappleBySourceEnds,
    TargetAttacks,
    TargetCastsSpell,
    TargetDealsDamage,
    TargetHits,
    TargetIsAttacked,
    TargetIsAttackedBySource,
    TargetIsDamaged,
}
