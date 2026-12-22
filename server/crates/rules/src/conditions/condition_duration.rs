use serde::Deserialize;

use crate::combatants::SavingThrow;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ConditionDuration {
    UntilRemoved,
    UntilEndOfNextTurn,
    UntilSaved {
        saving_throw: SavingThrow,
        maximum_turns: u32,
    },
}
