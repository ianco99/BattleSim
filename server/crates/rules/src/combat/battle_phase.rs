use crate::combatants::SideID;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BattlePhase {
    Setup,
    InProgress,
    Ended { winning_side_id: Option<SideID> },
}
