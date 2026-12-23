use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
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
