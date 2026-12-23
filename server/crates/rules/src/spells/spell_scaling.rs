use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SpellScaling {
    pub additional_dice: u32,
    pub additional_amount: u32,
    pub additional_targets: u32,
    pub slot_levels_per_upgrade: u32,
}

impl SpellScaling {
    pub fn upgrades_from(&self, additional_slot_levels: u32) -> u32 {
        additional_slot_levels / self.slot_levels_per_upgrade
    }
}

impl Default for SpellScaling {
    fn default() -> SpellScaling {
        SpellScaling {
            additional_dice: 0,
            additional_amount: 0,
            additional_targets: 0,
            slot_levels_per_upgrade: 1,
        }
    }
}
