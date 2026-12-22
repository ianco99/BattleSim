use serde::{Deserialize, Serialize};

use crate::effects::TurnMoment;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EffectEnding {
    WithConcentration,
    WithTurnOfCaster { moment: TurnMoment, round: u32 },
}

impl EffectEnding {
    pub fn is_over_at(&self, current_moment: TurnMoment, current_round: u32) -> bool {
        match *self {
            EffectEnding::WithConcentration => false,
            EffectEnding::WithTurnOfCaster { moment, round } => {
                moment == current_moment && current_round >= round
            }
        }
    }
}
