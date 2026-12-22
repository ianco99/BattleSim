use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpecialActionCost {
    #[default]
    Action,
    BonusAction,
    Free,
    Legendary,
    PartOfMultiattack {
        replaced_attack_count: u32,
    },
}
