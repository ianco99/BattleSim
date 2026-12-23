use std::fmt;

use serde::{Deserialize, Serialize};

use crate::effects::{EffectEnding, TurnMoment};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum EffectDuration {
    #[default]
    Instantaneous,
    Rounds {
        count: u32,
    },
    UntilEndOfNextTurn,
    Concentration {
        rounds: u32,
    },
}

impl EffectDuration {
    pub fn is_concentration(&self) -> bool {
        matches!(self, EffectDuration::Concentration { .. })
    }

    pub fn ending_from(&self, round_of_next_turn: u32) -> Option<EffectEnding> {
        match *self {
            EffectDuration::Instantaneous => None,
            EffectDuration::Rounds { count } => Some(EffectEnding::WithTurnOfCaster {
                moment: TurnMoment::Start,
                round: round_of_next_turn + count.saturating_sub(1),
            }),
            EffectDuration::UntilEndOfNextTurn => Some(EffectEnding::WithTurnOfCaster {
                moment: TurnMoment::End,
                round: round_of_next_turn,
            }),
            EffectDuration::Concentration { .. } => Some(EffectEnding::WithConcentration),
        }
    }

    pub fn last_round_of_concentration(&self, round_of_next_turn: u32) -> Option<u32> {
        match *self {
            EffectDuration::Concentration { rounds } => {
                Some(round_of_next_turn + rounds.saturating_sub(1))
            }
            _ => None,
        }
    }
}

impl fmt::Display for EffectDuration {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EffectDuration::Instantaneous => write!(formatter, "instantaneous"),
            EffectDuration::Rounds { count: 1 } => write!(formatter, "1 round"),
            EffectDuration::Rounds { count } => write!(formatter, "{count} rounds"),
            EffectDuration::UntilEndOfNextTurn => write!(formatter, "until the next turn ends"),
            EffectDuration::Concentration { rounds } => {
                write!(formatter, "concentration, {rounds} rounds")
            }
        }
    }
}
