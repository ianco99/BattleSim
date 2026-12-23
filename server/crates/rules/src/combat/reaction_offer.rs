use serde::{Deserialize, Serialize};

use crate::combatants::CombatantID;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReactionOffer {
    reactor_id: CombatantID,
    spell_indices: Vec<usize>,
    parry_bonus: Option<u32>,
}

impl ReactionOffer {
    pub fn new(
        reactor_id: CombatantID,
        spell_indices: Vec<usize>,
        parry_bonus: Option<u32>,
    ) -> ReactionOffer {
        ReactionOffer {
            reactor_id,
            spell_indices,
            parry_bonus,
        }
    }

    pub fn reactor_id(&self) -> CombatantID {
        self.reactor_id
    }

    pub fn spell_indices(&self) -> &[usize] {
        &self.spell_indices
    }

    pub fn includes_spell(&self, spell_index: usize) -> bool {
        self.spell_indices.contains(&spell_index)
    }

    pub fn parry_bonus(&self) -> Option<u32> {
        self.parry_bonus
    }
}
