use serde::{Deserialize, Serialize};

use crate::combatants::{AbilityCheck, CombatantID, SavingThrow};
use crate::conditions::{Binding, ConditionEnding};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ConditionDuration {
    UntilRemoved,
    UntilEndOfCurrentTurn,
    UntilEndOfNextTurn,
    UntilSaved {
        saving_throw: SavingThrow,
        maximum_turns: u32,
    },
    UntilFreed {
        #[serde(default)]
        escape_check: Option<AbilityCheck>,
        binding: Binding,
    },
    UntilEscaped {
        #[serde(default)]
        difficulty_class: Option<u32>,
    },
    UntilGrappleEnds,
}

impl ConditionDuration {
    pub fn ending_from(
        &self,
        round_of_next_turn: u32,
        source_id: CombatantID,
        source_difficulty_class: Option<u32>,
    ) -> ConditionEnding {
        match self {
            ConditionDuration::UntilRemoved => ConditionEnding::WhenRemoved,
            ConditionDuration::UntilEndOfCurrentTurn => ConditionEnding::AfterTurnInRound {
                last_round: round_of_next_turn.saturating_sub(1),
            },
            ConditionDuration::UntilEndOfNextTurn => ConditionEnding::AfterTurnInRound {
                last_round: round_of_next_turn,
            },
            ConditionDuration::UntilSaved {
                saving_throw,
                maximum_turns,
            } => ConditionEnding::WhenSaved {
                saving_throw: *saving_throw,
                last_round: round_of_next_turn + maximum_turns.saturating_sub(1),
            },
            ConditionDuration::UntilFreed {
                escape_check,
                binding,
            } => ConditionEnding::WhenFreed {
                escape_check: *escape_check,
                binding: binding.clone(),
            },
            ConditionDuration::UntilEscaped { difficulty_class } => ConditionEnding::WhenEscaped {
                difficulty_class: difficulty_class.or(source_difficulty_class),
            },
            ConditionDuration::UntilGrappleEnds => ConditionEnding::WithGrapple {
                grappler_id: source_id,
            },
        }
    }
}
