use serde::{Deserialize, Serialize};

use crate::combatants::CombatantID;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpportunityAttackOffer {
    reactor_id: CombatantID,
    attack_indices: Vec<usize>,
}

impl OpportunityAttackOffer {
    pub fn new(reactor_id: CombatantID, attack_indices: Vec<usize>) -> OpportunityAttackOffer {
        OpportunityAttackOffer {
            reactor_id,
            attack_indices,
        }
    }

    pub fn reactor_id(&self) -> CombatantID {
        self.reactor_id
    }

    pub fn attack_indices(&self) -> &[usize] {
        &self.attack_indices
    }

    pub fn includes_attack(&self, attack_index: usize) -> bool {
        self.attack_indices.contains(&attack_index)
    }
}
