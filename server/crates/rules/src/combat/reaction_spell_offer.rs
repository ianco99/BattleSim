use serde::{Deserialize, Serialize};

use crate::combatants::CombatantID;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReactionSpellOffer {
    reactor_id: CombatantID,
    spell_indices: Vec<usize>,
}

impl ReactionSpellOffer {
    pub fn new(reactor_id: CombatantID, spell_indices: Vec<usize>) -> ReactionSpellOffer {
        ReactionSpellOffer {
            reactor_id,
            spell_indices,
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
}
