use serde::{Deserialize, Serialize};

use crate::combat::{MoveStep, MovementSource, OpportunityAttackOffer};
use crate::combatants::CombatantID;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InterruptedMove {
    combatant_id: CombatantID,
    movement_source: MovementSource,
    remaining_steps: Vec<MoveStep>,
    offers: Vec<OpportunityAttackOffer>,
}

impl InterruptedMove {
    pub(crate) fn new(
        combatant_id: CombatantID,
        movement_source: MovementSource,
        remaining_steps: Vec<MoveStep>,
        offers: Vec<OpportunityAttackOffer>,
    ) -> InterruptedMove {
        InterruptedMove {
            combatant_id,
            movement_source,
            remaining_steps,
            offers,
        }
    }

    pub fn combatant_id(&self) -> CombatantID {
        self.combatant_id
    }

    pub fn movement_source(&self) -> MovementSource {
        self.movement_source
    }

    pub fn remaining_steps(&self) -> &[MoveStep] {
        &self.remaining_steps
    }

    pub fn offers(&self) -> &[OpportunityAttackOffer] {
        &self.offers
    }

    pub fn offer_to(&self, reactor_id: CombatantID) -> Option<&OpportunityAttackOffer> {
        self.offers
            .iter()
            .find(|offer: &&OpportunityAttackOffer| offer.reactor_id() == reactor_id)
    }

    pub(crate) fn remove_offer_to(&mut self, reactor_id: CombatantID) {
        self.offers
            .retain(|offer: &OpportunityAttackOffer| offer.reactor_id() != reactor_id);
    }
}
