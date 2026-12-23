use serde::{Deserialize, Serialize};

use crate::combat::{PendingAction, ReactionOffer};
use crate::combatants::CombatantID;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InterruptedAction {
    pending_action: PendingAction,
    offers: Vec<ReactionOffer>,
}

impl InterruptedAction {
    pub(crate) fn new(
        pending_action: PendingAction,
        offers: Vec<ReactionOffer>,
    ) -> InterruptedAction {
        InterruptedAction {
            pending_action,
            offers,
        }
    }

    pub fn pending_action(&self) -> &PendingAction {
        &self.pending_action
    }

    pub fn offers(&self) -> &[ReactionOffer] {
        &self.offers
    }

    pub fn offer_to(&self, reactor_id: CombatantID) -> Option<&ReactionOffer> {
        self.offers
            .iter()
            .find(|offer: &&ReactionOffer| offer.reactor_id() == reactor_id)
    }

    pub(crate) fn add_parry_bonus(&mut self, armor_class_bonus: u32) {
        if let PendingAction::Attack(pending_attack) = &mut self.pending_action {
            pending_attack.parry_bonus += armor_class_bonus;
        }
    }

    pub(crate) fn remove_offer_to(&mut self, reactor_id: CombatantID) {
        self.offers
            .retain(|offer: &ReactionOffer| offer.reactor_id() != reactor_id);
    }
}
