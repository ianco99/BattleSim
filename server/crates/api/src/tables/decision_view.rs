use rules::combat::Battle;
use rules::combatants::{CombatantID, SideID};
use serde::Serialize;
use ts_rs::TS;

use crate::tables::{Audience, BattleLog, TableSettings};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DecisionKind {
    OpportunityAttack,
    InterruptedAction,
    ReadiedAction,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ReactionOfferView {
    pub reactor_id: CombatantID,
    pub attack_indices: Vec<usize>,
    pub spell_indices: Vec<usize>,
    pub parry_bonus: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DecisionView {
    pub kind: DecisionKind,
    pub cause_id: CombatantID,
    pub interrupted_line: Option<String>,
    pub offers: Vec<ReactionOfferView>,
}

impl DecisionView {
    pub fn create(
        battle: &Battle,
        settings: &TableSettings,
        battle_log: &BattleLog,
        audience: Audience,
    ) -> Option<DecisionView> {
        let mut decision: DecisionView = DecisionView::find_pending(battle)?;
        if decision.kind == DecisionKind::InterruptedAction {
            decision.interrupted_line = battle_log.interrupted_line_for(audience, settings);
        }
        if audience == Audience::Players {
            decision.offers.retain(|offer: &ReactionOfferView| {
                let side_id: Option<SideID> = battle
                    .combatant(offer.reactor_id)
                    .map(|combatant| combatant.side_id());
                side_id == Some(TableSettings::party_side_id())
                    || settings.controller_of(offer.reactor_id).is_player()
            });
            if settings.is_concealed(decision.cause_id) && decision.offers.is_empty() {
                return None;
            }
        }
        Some(decision)
    }

    fn find_pending(battle: &Battle) -> Option<DecisionView> {
        if let Some(interrupted_action) = battle.interrupted_action() {
            let mut offers: Vec<ReactionOfferView> = Vec::new();
            for offer in interrupted_action.offers() {
                offers.push(ReactionOfferView {
                    reactor_id: offer.reactor_id(),
                    attack_indices: Vec::new(),
                    spell_indices: offer.spell_indices().to_vec(),
                    parry_bonus: offer.parry_bonus(),
                });
            }
            return Some(DecisionView {
                kind: DecisionKind::InterruptedAction,
                cause_id: interrupted_action.pending_action().actor_id(),
                interrupted_line: None,
                offers,
            });
        }

        if let Some(interrupted_move) = battle.interrupted_move() {
            let mut offers: Vec<ReactionOfferView> = Vec::new();
            for offer in interrupted_move.offers() {
                offers.push(ReactionOfferView {
                    reactor_id: offer.reactor_id(),
                    attack_indices: offer.attack_indices().to_vec(),
                    spell_indices: Vec::new(),
                    parry_bonus: None,
                });
            }
            return Some(DecisionView {
                kind: DecisionKind::OpportunityAttack,
                cause_id: interrupted_move.combatant_id(),
                interrupted_line: None,
                offers,
            });
        }

        let triggered_combatant_id: CombatantID = battle.triggered_combatant_id()?;
        Some(DecisionView {
            kind: DecisionKind::ReadiedAction,
            cause_id: triggered_combatant_id,
            interrupted_line: None,
            offers: vec![ReactionOfferView {
                reactor_id: triggered_combatant_id,
                attack_indices: Vec::new(),
                spell_indices: Vec::new(),
                parry_bonus: None,
            }],
        })
    }
}
