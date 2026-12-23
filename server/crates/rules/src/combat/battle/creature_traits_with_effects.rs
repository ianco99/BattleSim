use crate::actions::ActionOption;
use crate::battlefields::OccupiedSpace;
use crate::combat::{Battle, BattleEvent, PendingAttack, ReactionOffer, RuleViolation};
use crate::combatants::{Combatant, CombatantID, CreatureTrait, LifeState, SavingThrowThreat};
use crate::effects::{Effect, EffectContext};

impl Battle {
    pub(super) fn apply_auras_as_turn_starts(&mut self, combatant_id: CombatantID) {
        for owner_id in self.state.roster().combatant_ids() {
            for trait_index in 0..self.state.roster()[owner_id].stat_block().traits.len() {
                self.apply_aura_as_turn_starts(owner_id, trait_index, combatant_id);
            }
        }
    }

    fn apply_aura_as_turn_starts(
        &mut self,
        owner_id: CombatantID,
        trait_index: usize,
        combatant_id: CombatantID,
    ) {
        let owner: &Combatant = &self.state.roster()[owner_id];
        let creature_trait: CreatureTrait = owner.stat_block().traits[trait_index].clone();
        if let CreatureTrait::Aura {
            radius_in_feet,
            is_on_own_turn,
            is_sparing_allies,
            ..
        } = creature_trait
        {
            if owner.is_down() || is_on_own_turn != (owner_id == combatant_id) {
                return;
            }
            let mut target_ids: Vec<CombatantID> = Vec::new();
            for target_id in self.combatant_ids_around(owner_id, radius_in_feet, is_sparing_allies)
            {
                if is_on_own_turn || target_id == combatant_id {
                    target_ids.push(target_id);
                }
            }
            if !target_ids.is_empty() {
                self.use_trait_with_effects(owner_id, trait_index, creature_trait, &target_ids);
            }
        }
    }

    pub(super) fn trigger_death_bursts(&mut self) {
        while let Some((combatant_id, trait_index)) = self.next_death_burst() {
            let creature_trait: CreatureTrait =
                self.state.roster()[combatant_id].stat_block().traits[trait_index].clone();
            self.record(BattleEvent::ActionOptionExpended {
                combatant_id,
                action_option: ActionOption::Trait { trait_index },
            });
            if let CreatureTrait::DeathBurst { radius_in_feet, .. } = creature_trait {
                let target_ids: Vec<CombatantID> =
                    self.combatant_ids_around(combatant_id, radius_in_feet, false);
                self.use_trait_with_effects(combatant_id, trait_index, creature_trait, &target_ids);
            }
        }
    }

    fn next_death_burst(&self) -> Option<(CombatantID, usize)> {
        for combatant in self.state.roster().combatants() {
            if combatant.life_state() != LifeState::Dead || combatant.has_left() {
                continue;
            }
            for (trait_index, creature_trait) in combatant.stat_block().traits.iter().enumerate() {
                if matches!(creature_trait, CreatureTrait::DeathBurst { .. })
                    && !combatant.has_expended(ActionOption::Trait { trait_index })
                {
                    return Some((combatant.id(), trait_index));
                }
            }
        }
        None
    }

    pub(super) fn punish_touch(&mut self, pending_attack: &PendingAttack) {
        let attacker_id: CombatantID = pending_attack.attacker_id;
        let target_id: CombatantID = pending_attack.target_id;
        let is_touching: bool = !pending_attack.prepared_attack.range.is_ranged()
            && self.state.distance_between(attacker_id, target_id)
                <= OccupiedSpace::SMALLEST_SIDE_IN_FEET;
        if !is_touching {
            return;
        }

        let traits: Vec<CreatureTrait> = self.state.roster()[target_id].stat_block().traits.clone();
        for (trait_index, creature_trait) in traits.into_iter().enumerate() {
            if matches!(creature_trait, CreatureTrait::PunishingTouch { .. })
                && self.state.roster()[attacker_id].life_state() != LifeState::Dead
            {
                self.use_trait_with_effects(target_id, trait_index, creature_trait, &[attacker_id]);
            }
        }
    }

    fn use_trait_with_effects(
        &mut self,
        combatant_id: CombatantID,
        trait_index: usize,
        creature_trait: CreatureTrait,
        target_ids: &[CombatantID],
    ) {
        let mut effects: Vec<Effect> = creature_trait.effects().to_vec();
        if target_ids.len() > 1 {
            effects = Effect::with_damage_rolled(&effects, &mut self.dice_roller);
        }
        self.record(BattleEvent::TraitUsed {
            combatant_id,
            creature_trait,
        });
        let first_new_event_index: usize = self.event_log.len();
        for target_id in target_ids {
            self.apply_effects(
                &effects,
                EffectContext::without_attack_roll(
                    combatant_id,
                    ActionOption::Trait { trait_index },
                    *target_id,
                ),
            );
        }
        self.test_concentration_after_damage_since(first_new_event_index);
    }

    pub(super) fn parry_bonus_against(&self, pending_attack: &PendingAttack) -> Option<u32> {
        let target: &Combatant = &self.state.roster()[pending_attack.target_id];
        let attacker: &Combatant = &self.state.roster()[pending_attack.attacker_id];
        if pending_attack.prepared_attack.range.is_ranged()
            || !target.can_take_reaction()
            || !target.can_see(attacker, self.state.ruleset())
        {
            return None;
        }

        for creature_trait in &target.stat_block().traits {
            if let CreatureTrait::Parry { armor_class_bonus } = creature_trait {
                return Some(*armor_class_bonus);
            }
        }
        None
    }

    pub(super) fn resolve_parry(&mut self, combatant_id: CombatantID) -> Result<(), RuleViolation> {
        self.state.require_in_progress()?;
        self.state.roster().require(combatant_id)?;
        let armor_class_bonus: u32 = self
            .offer_to_answer_action(combatant_id)
            .and_then(ReactionOffer::parry_bonus)
            .ok_or(RuleViolation::NoReactionOffered { combatant_id })?;

        self.record(BattleEvent::ReactionUsed { combatant_id });
        self.record(BattleEvent::AttackParried {
            combatant_id,
            armor_class_bonus,
        });
        self.settle_consequences();
        Ok(())
    }

    pub(super) fn resists_legendarily(
        &mut self,
        combatant_id: CombatantID,
        threat: &SavingThrowThreat,
    ) -> bool {
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        let resource: String = CreatureTrait::LegendaryResistance.to_string();
        if threat.conditions.is_empty()
            || !combatant.has_trait(CreatureTrait::LegendaryResistance)
            || combatant.resource_count(&resource) == 0
        {
            return false;
        }

        self.record(BattleEvent::TraitUsed {
            combatant_id,
            creature_trait: CreatureTrait::LegendaryResistance,
        });
        self.spend_resource(combatant_id, &resource, 1);
        true
    }

    pub(super) fn charged_distance_in_feet(
        &self,
        attacker_id: CombatantID,
        target_id: CombatantID,
    ) -> u32 {
        let attacker: &Combatant = &self.state.roster()[attacker_id];
        let target_space: OccupiedSpace = self.state.roster()[target_id].space();
        let mut walked_positions = match self.state.turn_tracker().find_active_turn(attacker_id) {
            Some(active_turn) => active_turn.walked_positions().iter().rev(),
            None => return 0,
        };
        if walked_positions.next() != Some(&attacker.position()) {
            return 0;
        }

        let mut charged_distance_in_feet: u32 = 0;
        let mut walked_distance_in_feet: u32 = 0;
        let mut later_space: OccupiedSpace = attacker.space();
        for earlier_position in walked_positions {
            let earlier_space: OccupiedSpace = attacker.space_at(*earlier_position);
            let is_approaching: bool = self
                .state
                .battlefield()
                .distance_between_spaces(later_space, target_space)
                < self
                    .state
                    .battlefield()
                    .distance_between_spaces(earlier_space, target_space);
            walked_distance_in_feet += self
                .state
                .battlefield()
                .distance_in_feet(*earlier_position, later_space.position());
            let straight_distance_in_feet: u32 = self
                .state
                .battlefield()
                .distance_in_feet(*earlier_position, attacker.position());
            let allowance_for_rounding: u32 =
                straight_distance_in_feet / Battle::STRAIGHT_FEET_PER_ROUNDED_FOOT + 1;
            if !is_approaching
                || walked_distance_in_feet > straight_distance_in_feet + allowance_for_rounding
            {
                break;
            }
            charged_distance_in_feet = straight_distance_in_feet;
            later_space = earlier_space;
        }
        charged_distance_in_feet
    }
}
