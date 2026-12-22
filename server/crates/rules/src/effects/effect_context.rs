use crate::actions::ActionOption;
use crate::combatants::CombatantID;
use crate::effects::EffectSource;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EffectContext {
    pub source: EffectSource,
    pub target_id: CombatantID,
    pub had_advantage: bool,
    pub is_critical_hit: bool,
    pub is_damage_halved: bool,
    pub charged_distance_in_feet: u32,
}

impl EffectContext {
    pub fn without_attack_roll(
        combatant_id: CombatantID,
        action_option: ActionOption,
        target_id: CombatantID,
    ) -> EffectContext {
        EffectContext::from_source(
            EffectSource {
                combatant_id,
                action_option,
            },
            target_id,
        )
    }

    pub fn from_source(source: EffectSource, target_id: CombatantID) -> EffectContext {
        EffectContext {
            source,
            target_id,
            had_advantage: false,
            is_critical_hit: false,
            is_damage_halved: false,
            charged_distance_in_feet: 0,
        }
    }

    pub fn after_saving_throw(&self, is_damage_halved: bool) -> EffectContext {
        EffectContext {
            is_critical_hit: false,
            is_damage_halved,
            ..*self
        }
    }
}
