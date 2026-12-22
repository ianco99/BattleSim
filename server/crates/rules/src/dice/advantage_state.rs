use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdvantageState {
    Normal,
    Advantage,
    Disadvantage,
}

impl AdvantageState {
    pub fn from_circumstances(has_advantage: bool, has_disadvantage: bool) -> AdvantageState {
        match (has_advantage, has_disadvantage) {
            (true, false) => AdvantageState::Advantage,
            (false, true) => AdvantageState::Disadvantage,
            (true, true) | (false, false) => AdvantageState::Normal,
        }
    }
}
