use crate::combatants::CombatantID;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EffectContext {
    pub source_id: CombatantID,
    pub target_id: CombatantID,
    pub had_advantage: bool,
    pub is_critical_hit: bool,
    pub is_damage_halved: bool,
}

impl EffectContext {
    pub fn after_saving_throw(&self, is_damage_halved: bool) -> EffectContext {
        EffectContext {
            is_critical_hit: false,
            is_damage_halved,
            ..*self
        }
    }
}
