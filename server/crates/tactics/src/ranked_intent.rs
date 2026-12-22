use rules::combat::Intent;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RankedIntent {
    pub value: i64,
    pub intent: Intent,
}
