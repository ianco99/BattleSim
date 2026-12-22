use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpellEndTrigger {
    TargetAttacks,
    TargetCastsSpell,
    TargetDealsDamage,
    TargetIsAttacked,
}
