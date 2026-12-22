use serde::Deserialize;

use crate::spells::{SpellEnding, TurnMoment};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum SpellDuration {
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

impl SpellDuration {
    pub fn is_concentration(&self) -> bool {
        matches!(self, SpellDuration::Concentration { .. })
    }

    pub fn ending_from(&self, round_of_next_turn: u32) -> Option<SpellEnding> {
        match *self {
            SpellDuration::Instantaneous => None,
            SpellDuration::Rounds { count } => Some(SpellEnding::WithTurnOfCaster {
                moment: TurnMoment::Start,
                round: round_of_next_turn + count.saturating_sub(1),
            }),
            SpellDuration::UntilEndOfNextTurn => Some(SpellEnding::WithTurnOfCaster {
                moment: TurnMoment::End,
                round: round_of_next_turn,
            }),
            SpellDuration::Concentration { .. } => Some(SpellEnding::WithConcentration),
        }
    }

    pub fn last_round_of_concentration(&self, round_of_next_turn: u32) -> Option<u32> {
        match *self {
            SpellDuration::Concentration { rounds } => {
                Some(round_of_next_turn + rounds.saturating_sub(1))
            }
            _ => None,
        }
    }
}
