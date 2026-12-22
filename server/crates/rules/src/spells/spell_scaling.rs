use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SpellScaling {
    pub additional_dice: u32,
    pub additional_amount: u32,
    pub additional_targets: u32,
}
