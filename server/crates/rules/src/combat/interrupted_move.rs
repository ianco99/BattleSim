use crate::combat::{MoveStep, OpportunityAttackOffer};
use crate::combatants::CombatantID;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterruptedMove {
    combatant_id: CombatantID,
    remaining_steps: Vec<MoveStep>,
    offers: Vec<OpportunityAttackOffer>,
}

impl InterruptedMove {
    pub(crate) fn new(
        combatant_id: CombatantID,
        remaining_steps: Vec<MoveStep>,
        offers: Vec<OpportunityAttackOffer>,
    ) -> InterruptedMove {
        InterruptedMove {
            combatant_id,
            remaining_steps,
            offers,
        }
    }

    pub fn combatant_id(&self) -> CombatantID {
        self.combatant_id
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
