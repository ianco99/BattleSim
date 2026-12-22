use serde::Deserialize;

use crate::battlefields::AreaShape;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum SpellTargeting {
    Creatures { count: u32, is_sight_required: bool },
    Area { shape: AreaShape },
}
