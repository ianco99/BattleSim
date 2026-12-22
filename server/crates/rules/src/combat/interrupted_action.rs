use serde::{Deserialize, Serialize};

use crate::combat::{PendingAction, ReactionSpellOffer};
use crate::combatants::CombatantID;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InterruptedAction {
    pending_action: PendingAction,
    offers: Vec<ReactionSpellOffer>,
}

impl InterruptedAction {
    pub(crate) fn new(
        pending_action: PendingAction,
        offers: Vec<ReactionSpellOffer>,
    ) -> InterruptedAction {
        InterruptedAction {
            pending_action,
            offers,
        }
    }

    pub fn pending_action(&self) -> &PendingAction {
        &self.pending_action
    }

    pub fn offers(&self) -> &[ReactionSpellOffer] {
        &self.offers
    }

    pub fn offer_to(&self, reactor_id: CombatantID) -> Option<&ReactionSpellOffer> {
        self.offers
            .iter()
            .find(|offer: &&ReactionSpellOffer| offer.reactor_id() == reactor_id)
    }

    pub(crate) fn remove_offer_to(&mut self, reactor_id: CombatantID) {
        self.offers
            .retain(|offer: &ReactionSpellOffer| offer.reactor_id() != reactor_id);
    }
}
