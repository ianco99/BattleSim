use serde::Deserialize;

use crate::battlefields::AreaShape;
use crate::combatants::CreatureType;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum SpellTargeting {
    Caster,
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
    },
}
