use serde::{Deserialize, Serialize};

use crate::combatants::{Combatant, CreatureSize, CreatureType};
use crate::effects::EffectContext;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum EffectRequirement {
    AttackHadAdvantage,
    TargetIsNoLargerThan { size: CreatureSize },
    TargetIsNot { creature_type: CreatureType },
    TargetIsOneOf { creature_types: Vec<CreatureType> },
    TargetIsWounded,
}

impl EffectRequirement {
    pub fn is_met(&self, target: &Combatant, context: EffectContext) -> bool {
        match self {
            EffectRequirement::AttackHadAdvantage => context.had_advantage,
            EffectRequirement::TargetIsNoLargerThan { size } => target.stat_block().size <= *size,
            EffectRequirement::TargetIsNot { creature_type } => {
                target.stat_block().creature_type != *creature_type
            }
            EffectRequirement::TargetIsOneOf { creature_types } => {
                creature_types.contains(&target.stat_block().creature_type)
            }
            EffectRequirement::TargetIsWounded => target.hit_points().missing() > 0,
        }
    }
}
