use crate::spells::TurnMoment;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellEnding {
    WithConcentration,
    WithTurnOfCaster { moment: TurnMoment, round: u32 },
}

impl SpellEnding {
    pub fn is_over_at(&self, current_moment: TurnMoment, current_round: u32) -> bool {
        match *self {
            SpellEnding::WithConcentration => false,
            SpellEnding::WithTurnOfCaster { moment, round } => {
                moment == current_moment && current_round >= round
            }
        }
    }
}
