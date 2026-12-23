use crate::attacks::AttackDefinition;
use crate::battlefields::Position;
use crate::combat::{Battle, BattleEvent, InterruptedMove, OpportunityAttackOffer, RuleViolation};
use crate::combatants::{Combatant, CombatantID, CreatureTrait};

impl Battle {
    pub(super) fn opportunity_attack_offers(
        &self,
        mover_id: CombatantID,
        from: Position,
        to: Position,
    ) -> Vec<OpportunityAttackOffer> {
        let mut offers: Vec<OpportunityAttackOffer> = Vec::new();
        for reactor in self.state.roster().combatants_other_than(mover_id) {
            if let Some(offer) = self.opportunity_attack_offer(reactor.id(), mover_id, from, to) {
                offers.push(offer);
            }
        }
        offers
    }

    pub(super) fn opportunity_attack_offer(
        &self,
        reactor_id: CombatantID,
        mover_id: CombatantID,
        from: Position,
        to: Position,
    ) -> Option<OpportunityAttackOffer> {
        let has_disengaged: bool = match self.state.turn_tracker().find_active_turn(mover_id) {
            Some(active_turn) => active_turn.has_disengaged(),
            None => false,
        };
        let mover: &Combatant = &self.state.roster()[mover_id];
        let reactor: &Combatant = &self.state.roster()[reactor_id];
        if has_disengaged
            || reactor.side_id() == mover.side_id()
            || reactor.conditions().is_charmed_by(mover_id)
            || self.is_grappled_by(reactor_id, mover_id)
            || !reactor.can_take_reaction()
            || !reactor.can_see(mover, self.state.ruleset())
            || mover.has_trait(CreatureTrait::Flyby)
        {
            return None;
        }

        let attack_indices: Vec<usize> = reactor.melee_attacks_losing_reach(
            self.state
                .battlefield()
                .distance_between_spaces(reactor.space(), mover.space_at(from)),
            self.state
                .battlefield()
                .distance_between_spaces(reactor.space(), mover.space_at(to)),
        );
        if attack_indices.is_empty() {
            return None;
        }

        Some(OpportunityAttackOffer::new(reactor_id, attack_indices))
    }

    pub(super) fn resolve_opportunity_attack(
        &mut self,
        combatant_id: CombatantID,
        attack_index: usize,
    ) -> Result<(), RuleViolation> {
        let interrupted_move: &InterruptedMove = self.require_reaction_offer(combatant_id)?;
        let target_id: CombatantID = interrupted_move.combatant_id();
        let is_attack_offered: bool = match interrupted_move.offer_to(combatant_id) {
            Some(offer) => offer.includes_attack(attack_index),
            None => false,
        };
        if !is_attack_offered {
            return Err(RuleViolation::AttackNotOffered {
                combatant_id,
                attack_index,
            });
        }
        let attack: AttackDefinition = self.require_ready_attack(combatant_id, attack_index)?;

        self.record(BattleEvent::ReactionUsed { combatant_id });
        self.make_attack(combatant_id, target_id, attack_index, &attack);
        self.settle_consequences();
        Ok(())
    }

    pub(super) fn resolve_decline_reaction(
        &mut self,
        combatant_id: CombatantID,
    ) -> Result<(), RuleViolation> {
        if self.offer_to_answer_action(combatant_id).is_none()
            && self.state.triggered_combatant_id() != Some(combatant_id)
        {
            self.require_reaction_offer(combatant_id)?;
        }

        self.record(BattleEvent::ReactionDeclined { combatant_id });
        self.settle_consequences();
        Ok(())
    }

    fn require_reaction_offer(
        &self,
        combatant_id: CombatantID,
    ) -> Result<&InterruptedMove, RuleViolation> {
        self.state.require_in_progress()?;
        self.state.roster().require(combatant_id)?;
        if self.state.interrupted_action().is_some() {
            self.state.require_no_awaited_reaction()?;
        }

        match self.state.interrupted_move() {
            Some(interrupted_move) if interrupted_move.offer_to(combatant_id).is_some() => {
                Ok(interrupted_move)
            }
            _ => Err(RuleViolation::NoReactionOffered { combatant_id }),
        }
    }
}
