use crate::attacks::{AttackBonus, AttackRange, DamageType};
use crate::dice::DiceExpression;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttackDefinition {
    pub name: String,
    pub range: AttackRange,
    pub attack_bonus: AttackBonus,
    pub damage: DiceExpression,
    pub damage_type: DamageType,
}
