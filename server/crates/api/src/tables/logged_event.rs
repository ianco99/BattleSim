use rules::combat::BattleEvent;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoggedEvent {
    pub event: BattleEvent,
    pub step_number: u32,
    pub is_concealed: bool,
}
