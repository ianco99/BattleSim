use crate::actions::ActionCost;
use crate::spells::Spell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpellCastThisTurn {
    pub spell_level: u32,
    pub casting_time: ActionCost,
}

impl SpellCastThisTurn {
    pub fn is_cantrip(&self) -> bool {
        self.spell_level == Spell::CANTRIP_LEVEL
    }
}
