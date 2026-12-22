use std::fmt;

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

impl fmt::Display for EffectRequirement {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EffectRequirement::AttackHadAdvantage => write!(formatter, "with advantage"),
            EffectRequirement::TargetIsNoLargerThan { size } => {
                write!(formatter, "against {size:?} or smaller creatures")
            }
            EffectRequirement::TargetIsNot { creature_type } => {
                write!(formatter, "except against {creature_type:?}")
            }
            EffectRequirement::TargetIsOneOf { creature_types } => {
                write!(formatter, "only against {creature_types:?}")
            }
            EffectRequirement::TargetIsWounded => write!(formatter, "against wounded creatures"),
        }
    }
}
