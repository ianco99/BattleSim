use std::fmt;

use serde::{Deserialize, Serialize};

use crate::combatants::{CombatantID, Skill};
use crate::dice::D20Roll;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContestedCheck {
    pub combatant_id: CombatantID,
    pub skill: Skill,
    pub check_roll: D20Roll,
    pub check_bonus: i64,
    pub check_total: i64,
}

impl fmt::Display for ContestedCheck {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{:?} d20 {} {:+} = {}",
            self.skill, self.check_roll, self.check_bonus, self.check_total
        )
    }
}
