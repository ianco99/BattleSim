use crate::actions::ReadiedResponse;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadiedAction {
    pub trigger: String,
    pub response: ReadiedResponse,
}
