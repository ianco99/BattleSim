use rules::combat::BattlePhase;
use rules::combatants::SideID;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BattleEnding {
    Won { side_id: SideID },
    NobodyLeft,
    Undecided,
    Interrupted,
}

impl BattleEnding {
    pub fn of(phase: BattlePhase) -> BattleEnding {
        match phase {
            BattlePhase::Ended {
                winning_side_id: Some(side_id),
            } => BattleEnding::Won { side_id },
            BattlePhase::Ended {
                winning_side_id: None,
            } => BattleEnding::NobodyLeft,
            BattlePhase::Setup | BattlePhase::InProgress => BattleEnding::Undecided,
        }
    }
}
