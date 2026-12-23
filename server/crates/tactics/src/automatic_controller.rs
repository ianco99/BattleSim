use rules::actions::{ActionCost, BasicAction, ReadiedResponse};
use rules::combat::{
    Battle, Intent, InterruptedMove, OpportunityAttackOffer, PendingAction, ReactionOffer,
    TurnState,
};
use rules::combatants::{Combatant, CombatantID};
use rules::conditions::Condition;

use crate::approach::Approach;
use crate::area_advisor::AreaAdvisor;
use crate::attack_advisor::AttackAdvisor;
use crate::legendary_advisor::LegendaryAdvisor;
use crate::ranked_intent::RankedIntent;
use crate::special_action_advisor::SpecialActionAdvisor;
use crate::spell_advisor::SpellAdvisor;
use crate::surroundings::Surroundings;

pub struct AutomaticController<'battle> {
    surroundings: Surroundings<'battle>,
}

impl<'battle> AutomaticController<'battle> {
    pub fn of(
        battle: &'battle Battle,
        combatant_id: CombatantID,
    ) -> Option<AutomaticController<'battle>> {
        let combatant: &Combatant = battle.combatant(combatant_id)?;
        Some(AutomaticController {
            surroundings: Surroundings { battle, combatant },
        })
    }

    pub fn intents_by_preference(&self) -> Vec<Intent> {
        let battle: &'battle Battle = self.surroundings.battle;
        let combatant_id: CombatantID = self.surroundings.combatant.id();
        if let Some(interrupted_action) = battle.interrupted_action()
            && let Some(offer) = interrupted_action.offer_to(combatant_id)
        {
            return self.answers_to_action(offer);
        }
        if let Some(interrupted_move) = battle.interrupted_move()
            && let Some(offer) = interrupted_move.offer_to(combatant_id)
        {
            return self.answers_to_opportunity(interrupted_move, offer);
        }
        if battle.triggered_combatant_id() == Some(combatant_id) {
            return self.answers_to_trigger();
        }

        let mut intents: Vec<Intent> = Vec::new();
        for turn in battle.active_turns() {
            if turn.combatant_id() == combatant_id && self.surroundings.combatant.can_act() {
                intents.extend(self.turn_intents(turn));
            }
        }
        intents.push(Intent::EndTurn { combatant_id });
        intents
    }

    pub fn legendary_intents(&self) -> Vec<Intent> {
        LegendaryAdvisor::new(self.surroundings).intents_by_preference()
    }

    fn turn_intents(&self, turn: &'battle TurnState) -> Vec<Intent> {
        let attack_advisor: AttackAdvisor<'battle> = AttackAdvisor::new(self.surroundings, turn);
        let mut intents: Vec<Intent> = Vec::new();
        if !attack_advisor.has_attack_in_reach() {
            intents.extend(self.intents_to_break_free());
        }
        intents.extend(self.intents_to_get_ready(turn));

        let mut ranked_intents: Vec<RankedIntent> = attack_advisor.ranked_attacks();
        ranked_intents.extend(attack_advisor.ranked_moves_into_reach());
        ranked_intents.extend(
            SpecialActionAdvisor::new(self.surroundings).ranked_special_actions(&attack_advisor),
        );
        ranked_intents.extend(SpellAdvisor::new(self.surroundings).ranked_spells());
        ranked_intents.extend(AreaAdvisor::new(self.surroundings).ranked_area_moves());
        intents.extend(RankedIntent::worthwhile_by_preference(ranked_intents));

        intents.extend(Approach::new(self.surroundings, turn).intents());
        intents
    }

    fn intents_to_break_free(&self) -> Vec<Intent> {
        let combatant: &Combatant = self.surroundings.combatant;
        let mut intents: Vec<Intent> = Vec::new();
        for active_condition in combatant.conditions().all() {
            let condition: Condition = active_condition.condition();
            if combatant.can_try_to_escape(active_condition) {
                intents.push(Intent::BreakFree {
                    combatant_id: combatant.id(),
                    condition,
                });
            }
            if active_condition.ending().binding().is_none() {
                continue;
            }
            for (attack_index, _) in combatant.stat_block().attacks.iter().enumerate() {
                intents.push(Intent::AttackBinding {
                    attacker_id: combatant.id(),
                    bound_combatant_id: combatant.id(),
                    condition,
                    attack_index,
                });
            }
        }
        intents
    }

    fn intents_to_get_ready(&self, turn: &TurnState) -> Vec<Intent> {
        let combatant: &Combatant = self.surroundings.combatant;
        let combatant_id: CombatantID = combatant.id();
        let mut intents: Vec<Intent> = Vec::new();
        if combatant.conditions().has(Condition::Prone) {
            intents.push(Intent::StandUp { combatant_id });
        }

        if !self.has_ranged_attack() {
            return intents;
        }
        let is_an_enemy_next_to_it: bool = match self.surroundings.nearest_enemy() {
            Some(nearest_enemy) => self.surroundings.is_next_to(nearest_enemy),
            None => false,
        };
        if is_an_enemy_next_to_it
            && combatant.can_take_as_bonus_action(BasicAction::Disengage)
            && let Some(safest_spot) = self.surroundings.safest_spot()
        {
            if turn.has_disengaged() {
                intents.push(Intent::Move {
                    combatant_id,
                    waypoints: vec![safest_spot],
                });
            } else if !turn.has_used_bonus_action() {
                intents.push(Intent::Disengage {
                    combatant_id,
                    action_cost: ActionCost::BonusAction,
                });
            }
        }
        if !turn.has_used_bonus_action()
            && !turn.has_used_action()
            && combatant.can_take_as_bonus_action(BasicAction::Hide)
            && combatant.hiding_stealth_total().is_none()
        {
            intents.push(Intent::Hide {
                combatant_id,
                action_cost: ActionCost::BonusAction,
            });
        }
        intents
    }

    fn has_ranged_attack(&self) -> bool {
        for attack in &self.surroundings.combatant.stat_block().attacks {
            if attack.range.is_ranged() {
                return true;
            }
        }
        false
    }

    fn answers_to_action(&self, offer: &ReactionOffer) -> Vec<Intent> {
        let mut intents: Vec<Intent> = Vec::new();
        if self.is_saved_by_parrying(offer) {
            intents.push(Intent::Parry {
                combatant_id: self.surroundings.combatant.id(),
            });
        }
        intents.push(
            SpellAdvisor::new(self.surroundings).answer_to_offered_spells(offer.spell_indices()),
        );
        intents.push(self.refusal());
        intents
    }

    fn is_saved_by_parrying(&self, offer: &ReactionOffer) -> bool {
        if let Some(parry_bonus) = offer.parry_bonus()
            && let Some(interrupted_action) = self.surroundings.battle.interrupted_action()
            && let PendingAction::Attack(pending_attack) = interrupted_action.pending_action()
        {
            return pending_attack
                .would_miss_against(self.surroundings.combatant.armor_class() + parry_bonus);
        }
        false
    }

    fn answers_to_opportunity(
        &self,
        interrupted_move: &InterruptedMove,
        offer: &OpportunityAttackOffer,
    ) -> Vec<Intent> {
        let mut intents: Vec<Intent> = Vec::new();
        if let Some(target) = self
            .surroundings
            .battle
            .combatant(interrupted_move.combatant_id())
        {
            intents.push(Intent::TakeOpportunityAttack {
                combatant_id: self.surroundings.combatant.id(),
                attack_index: AttackAdvisor::best_opportunity_attack(
                    self.surroundings,
                    target,
                    offer.attack_indices(),
                ),
            });
        }
        intents.push(self.refusal());
        intents
    }

    fn answers_to_trigger(&self) -> Vec<Intent> {
        let mut intents: Vec<Intent> = Vec::new();
        let combatant: &Combatant = self.surroundings.combatant;
        if let Some(readied_action) = combatant.readied_action()
            && let ReadiedResponse::Attack { .. } = readied_action.response
        {
            for enemy in self.surroundings.standing_enemies() {
                intents.push(Intent::TakeReadiedAttack {
                    combatant_id: combatant.id(),
                    target_id: enemy.id(),
                });
            }
        }
        intents.push(self.refusal());
        intents
    }

    fn refusal(&self) -> Intent {
        Intent::DeclineReaction {
            combatant_id: self.surroundings.combatant.id(),
        }
    }
}
