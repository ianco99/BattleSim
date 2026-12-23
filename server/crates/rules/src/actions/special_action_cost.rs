use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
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
