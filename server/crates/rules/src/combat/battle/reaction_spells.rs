use crate::actions::{ActionAim, ReactionTrigger};
use crate::attacks::AttackOutcome;
use crate::combat::{
    Battle, BattleEvent, InterruptedAction, PendingAction, PendingAttack, PendingSpell,
    PlannedSpell, ReactionOffer, RuleViolation,
};
use crate::combatants::{Combatant, CombatantID, LifeState};
use crate::spells::{Spell, Spellcasting};

impl Battle {
    pub(super) fn reaction_spell_offers(
        &self,
        target_ids: &[CombatantID],
        reaction_trigger: &ReactionTrigger,
    ) -> Vec<ReactionOffer> {
        let mut offers: Vec<ReactionOffer> = Vec::new();
        if !self.state.is_in_progress() {
            return offers;
        }

        for (target_position, target_id) in target_ids.iter().enumerate() {
            if target_ids[..target_position].contains(target_id) {
                continue;
            }
            let spell_indices: Vec<usize> =
                self.castable_reaction_spells(*target_id, reaction_trigger);
            if !spell_indices.is_empty() {
                offers.push(ReactionOffer::new(*target_id, spell_indices, None));
            }
        }
        offers
    }

    pub(super) fn offers_to_answer_hit(
        &self,
        pending_attack: &PendingAttack,
    ) -> Vec<ReactionOffer> {
        if !self.state.is_in_progress() {
            return Vec::new();
        }

        let target_id: CombatantID = pending_attack.target_id;
        let spell_indices: Vec<usize> =
            self.castable_reaction_spells(target_id, &ReactionTrigger::HitByAttack);
        let parry_bonus: Option<u32> = self.parry_bonus_against(pending_attack);
        if spell_indices.is_empty() && parry_bonus.is_none() {
            return Vec::new();
        }
        vec![ReactionOffer::new(target_id, spell_indices, parry_bonus)]
    }

    fn castable_reaction_spells(
        &self,
        combatant_id: CombatantID,
        reaction_trigger: &ReactionTrigger,
    ) -> Vec<usize> {
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        let mut spell_indices: Vec<usize> = Vec::new();
        let spellcasting: &Spellcasting = match combatant.spellcasting() {
            Some(spellcasting) if combatant.can_take_reaction() => spellcasting,
            _ => return spell_indices,
        };
        for (spell_index, spell) in spellcasting.spells.iter().enumerate() {
            if spell.reaction_triggers.contains(reaction_trigger)
                && combatant.lowest_casting_level_of(spell).is_some()
                && (combatant.can_speak_spells() || !spell.is_verbal)
                && self.can_cast_after_earlier_spells(combatant_id, spell)
            {
                spell_indices.push(spell_index);
            }
        }
        spell_indices
    }

    pub(super) fn resolve_cast_reaction_spell(
        &mut self,
        caster_id: CombatantID,
        spell_index: usize,
        casting_level: u32,
    ) -> Result<(), RuleViolation> {
        self.require_spell_offer(caster_id, spell_index)?;
        let (_, spell): (&Spellcasting, &Spell) =
            self.state.roster().require_spell(caster_id, spell_index)?;
        self.require_casting_level(caster_id, spell, casting_level)?;
        let planned_spell: PlannedSpell =
            self.prepare_spell(caster_id, spell_index, casting_level, &ActionAim::Oneself)?;

        self.perform_spell(caster_id, spell_index, ActionAim::Oneself, planned_spell);
        self.settle_consequences();
        Ok(())
    }

    fn require_spell_offer(
        &self,
        combatant_id: CombatantID,
        spell_index: usize,
    ) -> Result<(), RuleViolation> {
        self.state.require_in_progress()?;
        self.state.roster().require(combatant_id)?;

        let offer: &ReactionOffer = match self.offer_to_answer_action(combatant_id) {
            Some(offer) => offer,
            None => return Err(RuleViolation::NoReactionOffered { combatant_id }),
        };
        if !offer.includes_spell(spell_index) {
            return Err(RuleViolation::SpellNotOffered {
                combatant_id,
                spell_index,
            });
        }
        Ok(())
    }

    pub(super) fn offer_to_answer_action(
        &self,
        combatant_id: CombatantID,
    ) -> Option<&ReactionOffer> {
        self.state.interrupted_action()?.offer_to(combatant_id)
    }

    pub(super) fn settle_interrupted_action(&mut self) {
        let interrupted_action: InterruptedAction = match self.state.interrupted_action() {
            Some(interrupted_action) => interrupted_action.clone(),
            None => return,
        };

        let mut is_waiting_for_reaction: bool = false;
        for offer in interrupted_action.offers() {
            if self.state.roster()[offer.reactor_id()].can_take_reaction() {
                is_waiting_for_reaction = true;
            } else {
                self.record(BattleEvent::ReactionOfferWithdrawn {
                    combatant_id: offer.reactor_id(),
                });
            }
        }
        if is_waiting_for_reaction {
            return;
        }

        match interrupted_action.pending_action() {
            PendingAction::Attack(pending_attack) => self.resume_attack(pending_attack),
            PendingAction::Spell(pending_spell) => self.resume_spell(pending_spell),
        }
        self.settle_consequences();
    }

    fn resume_attack(&mut self, pending_attack: &PendingAttack) {
        let outcome: AttackOutcome = self.outcome_of(pending_attack);
        self.record(BattleEvent::AttackResumed {
            attacker_id: pending_attack.attacker_id,
            target_id: pending_attack.target_id,
            action_option: pending_attack.prepared_attack.action_option,
            attack_total: pending_attack.attack_total,
            target_armor_class: self.armor_class_against(pending_attack),
            outcome,
        });
        if self.state.roster()[pending_attack.target_id].life_state() != LifeState::Dead {
            self.land_attack(pending_attack, outcome);
        }
        self.make_attacks_in_a_row(
            pending_attack.attacker_id,
            &pending_attack.prepared_attack,
            &pending_attack.later_target_ids,
        );
    }

    fn resume_spell(&mut self, pending_spell: &PendingSpell) {
        self.record(BattleEvent::SpellResumed {
            caster_id: pending_spell.caster_id,
            spell_index: pending_spell.spell_index,
        });
        self.apply_spell_automatically(
            pending_spell.caster_id,
            pending_spell.spell_index,
            &pending_spell.planned_spell,
        );
    }
}
