use serde::{Deserialize, Serialize};

use crate::combatants::CombatantID;
use crate::effects::Effect;
use crate::spells::Spell;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedSpell {
    pub spell: Spell,
    pub casting_level: u32,
    pub target_ids: Vec<CombatantID>,
    pub effects: Vec<Effect>,
    pub attack_bonus: i64,
    pub difficulty_class: u32,
}
