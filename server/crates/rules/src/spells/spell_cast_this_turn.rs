use serde::{Deserialize, Serialize};

use crate::actions::CastingTime;
use crate::spells::Spell;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpellCastThisTurn {
    pub spell_level: u32,
    pub casting_time: CastingTime,
}

impl SpellCastThisTurn {
    pub fn is_cantrip(&self) -> bool {
        self.spell_level == Spell::CANTRIP_LEVEL
    }

    pub fn is_action_cantrip(&self) -> bool {
        self.is_cantrip() && self.casting_time == CastingTime::Action
    }
}
