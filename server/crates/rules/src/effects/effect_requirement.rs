use serde::Deserialize;

use crate::combatants::{Combatant, CreatureSize, CreatureType};
use crate::effects::EffectContext;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum EffectRequirement {
    AttackHadAdvantage,
    TargetIsNoLargerThan { size: CreatureSize },
    TargetIsNot { creature_type: CreatureType },
}

impl EffectRequirement {
    pub fn is_met(&self, target: &Combatant, context: EffectContext) -> bool {
        match *self {
            EffectRequirement::AttackHadAdvantage => context.had_advantage,
            EffectRequirement::TargetIsNoLargerThan { size } => target.stat_block().size <= size,
            EffectRequirement::TargetIsNot { creature_type } => {
                target.stat_block().creature_type != creature_type
            }
        }
    }
}
