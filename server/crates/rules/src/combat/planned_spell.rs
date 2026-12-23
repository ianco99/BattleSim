use serde::{Deserialize, Serialize};

use crate::areas::{ActiveArea, AreaMoment};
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
    pub active_area: Option<ActiveArea>,
}

impl PlannedSpell {
    pub fn acts_at_once(&self) -> bool {
        match &self.active_area {
            Some(active_area) => active_area.acts_when(AreaMoment::AreaAppears),
            None => !self.target_ids.is_empty(),
        }
    }
}
