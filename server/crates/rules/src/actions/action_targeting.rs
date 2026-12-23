use serde::{Deserialize, Serialize};

use crate::battlefields::AreaShape;
use crate::combatants::CreatureType;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ActionTargeting {
    #[serde(rename = "self")]
    Oneself,
    Creatures {
        count: u32,
        #[serde(default)]
        can_repeat_targets: bool,
        is_sight_required: bool,
        #[serde(default)]
        creature_type: Option<CreatureType>,
    },
    Area {
        shape: AreaShape,
        #[serde(default)]
        is_sparing_allies: bool,
    },
    Space,
}

impl Default for ActionTargeting {
    fn default() -> ActionTargeting {
        ActionTargeting::Creatures {
            count: 1,
            can_repeat_targets: false,
            is_sight_required: true,
            creature_type: None,
        }
    }
}
