use std::fmt;

use serde::{Deserialize, Serialize};

use crate::combatants::{Combatant, CreatureSize, CreatureType};
use crate::conditions::{Condition, ConditionKind};
use crate::effects::EffectContext;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum EffectRequirement {
    AttackHadAdvantage,
    AttackerMovedStraight { distance_in_feet: u32 },
    Not { requirement: Box<EffectRequirement> },
    SourceIsBloodied,
    TargetHasCondition { condition: ConditionKind },
    TargetIsBloodied,
    TargetIsGrappledBySource,
    TargetIsNoLargerThan { size: CreatureSize },
    TargetIsNot { creature_type: CreatureType },
    TargetIsOneOf { creature_types: Vec<CreatureType> },
    TargetIsWounded,
}

impl EffectRequirement {
    pub fn is_met(&self, target: &Combatant, source: &Combatant, context: EffectContext) -> bool {
        match self {
            EffectRequirement::AttackHadAdvantage => context.had_advantage,
            EffectRequirement::AttackerMovedStraight { distance_in_feet } => {
                context.charged_distance_in_feet >= *distance_in_feet
            }
            EffectRequirement::Not { requirement } => !requirement.is_met(target, source, context),
            EffectRequirement::SourceIsBloodied => source.hit_points().is_bloodied(),
            EffectRequirement::TargetHasCondition { condition } => {
                target.conditions().has_kind(*condition)
            }
            EffectRequirement::TargetIsBloodied => target.hit_points().is_bloodied(),
            EffectRequirement::TargetIsGrappledBySource => {
                target.conditions().has(Condition::Grappled {
                    grappler_id: source.id(),
                })
            }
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
            EffectRequirement::AttackerMovedStraight { distance_in_feet } => {
                write!(formatter, "after charging {distance_in_feet} ft")
            }
            EffectRequirement::Not { requirement } => write!(formatter, "except {requirement}"),
            EffectRequirement::SourceIsBloodied => write!(formatter, "while bloodied"),
            EffectRequirement::TargetHasCondition { condition } => {
                write!(formatter, "against {condition:?} creatures")
            }
            EffectRequirement::TargetIsBloodied => write!(formatter, "against bloodied creatures"),
            EffectRequirement::TargetIsGrappledBySource => {
                write!(formatter, "against creatures it grapples")
            }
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
