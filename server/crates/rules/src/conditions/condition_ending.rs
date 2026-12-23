use std::fmt;

use serde::{Deserialize, Serialize};

use crate::combatants::{AbilityCheck, CombatantID, SavingThrow};
use crate::conditions::Binding;
use crate::effects::EffectSource;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConditionEnding {
    WhenRemoved,
    AfterTurnInRound {
        last_round: u32,
    },
    WhenSaved {
        saving_throw: SavingThrow,
        last_round: u32,
    },
    WhenFreed {
        escape_check: Option<AbilityCheck>,
        binding: Binding,
    },
    WhenEscaped {
        difficulty_class: Option<u32>,
    },
    WithGrapple {
        grappler_id: CombatantID,
    },
    WithEffect {
        source: EffectSource,
    },
}

impl ConditionEnding {
    pub fn is_over_after_turn_in(&self, round: u32) -> bool {
        match *self {
            ConditionEnding::AfterTurnInRound { last_round }
            | ConditionEnding::WhenSaved { last_round, .. } => round >= last_round,
            ConditionEnding::WhenRemoved
            | ConditionEnding::WhenFreed { .. }
            | ConditionEnding::WhenEscaped { .. }
            | ConditionEnding::WithGrapple { .. }
            | ConditionEnding::WithEffect { .. } => false,
        }
    }

    pub fn repeated_saving_throw(&self) -> Option<SavingThrow> {
        match *self {
            ConditionEnding::WhenSaved { saving_throw, .. } => Some(saving_throw),
            _ => None,
        }
    }

    pub fn escape_check(&self) -> Option<AbilityCheck> {
        match *self {
            ConditionEnding::WhenFreed { escape_check, .. } => escape_check,
            _ => None,
        }
    }

    pub fn has_escape_check(&self) -> bool {
        self.escape_check().is_some() || matches!(self, ConditionEnding::WhenEscaped { .. })
    }

    pub fn grappler_id(&self) -> Option<CombatantID> {
        match *self {
            ConditionEnding::WithGrapple { grappler_id } => Some(grappler_id),
            _ => None,
        }
    }

    pub fn binding(&self) -> Option<&Binding> {
        match self {
            ConditionEnding::WhenFreed { binding, .. } => Some(binding),
            _ => None,
        }
    }

    pub fn effect_source(&self) -> Option<EffectSource> {
        match *self {
            ConditionEnding::WithEffect { source } => Some(source),
            _ => None,
        }
    }

    pub(crate) fn set_binding_hit_points(&mut self, hit_points: u32) {
        if let ConditionEnding::WhenFreed { binding, .. } = self {
            binding.hit_points = hit_points;
        }
    }
}

impl fmt::Display for ConditionEnding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConditionEnding::WhenRemoved => write!(formatter, "until removed"),
            ConditionEnding::AfterTurnInRound { last_round } => {
                write!(formatter, "until their turn ends in round {last_round}")
            }
            ConditionEnding::WhenSaved {
                saving_throw,
                last_round,
            } => write!(
                formatter,
                "until their turn ends in round {last_round}, with a {saving_throw} at the end of each turn"
            ),
            ConditionEnding::WhenFreed {
                escape_check: Some(escape_check),
                binding,
            } => write!(
                formatter,
                "until a {escape_check} breaks the {binding} or an attack destroys it"
            ),
            ConditionEnding::WhenFreed {
                escape_check: None,
                binding,
            } => write!(formatter, "until an attack destroys the {binding}"),
            ConditionEnding::WhenEscaped {
                difficulty_class: Some(difficulty_class),
            } => write!(
                formatter,
                "until a DC {difficulty_class} Athletics or Acrobatics check breaks the hold"
            ),
            ConditionEnding::WhenEscaped {
                difficulty_class: None,
            } => write!(
                formatter,
                "until an Athletics or Acrobatics check beats the grappler's Athletics"
            ),
            ConditionEnding::WithGrapple { .. } => write!(formatter, "until the grapple ends"),
            ConditionEnding::WithEffect { .. } => write!(formatter, "until the effect ends"),
        }
    }
}
