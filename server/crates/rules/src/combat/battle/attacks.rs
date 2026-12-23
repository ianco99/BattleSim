use crate::actions::ActionOption;
use crate::attacks::{AttackCost, AttackDefinition, AttackOutcome, AttackRange, Multiattack};
use crate::combat::{
    Battle, BattleEvent, PendingAction, PendingAttack, PreparedAttack, ReactionOffer,
    RuleViolation, TurnState,
};
use crate::combatants::{Combatant, CombatantID, CreatureTrait, LifeState};
use crate::dice::{AdvantageState, D20Roll, DiceExpression};
use crate::effects::{
    ActiveEffects, Effect, EffectContext, EffectEndTrigger, EffectSource, LastingEffect,
    RollModifier, RollPurpose,
};
use crate::rulesets::Ruleset;

impl Battle {
    const RANGED_ATTACK_NEARBY_ENEMY_DISTANCE_IN_FEET: u32 = 5;

    pub(super) fn resolve_attack(
        &mut self,
        attacker_id: CombatantID,
        target_id: CombatantID,
        attack_index: usize,
    ) -> Result<(), RuleViolation> {
        let attack: AttackDefinition = self.require_attack_on_turn(attacker_id, attack_index)?;
        self.require_target_open_to_harm(attacker_id, target_id)?;
        self.require_target_in_reach(attacker_id, target_id, &attack)?;

        self.record_attack_use(attacker_id, &attack);
        self.make_attack(attacker_id, target_id, attack_index, &attack);
        self.settle_consequences();
        Ok(())
    }

    pub(super) fn require_attack_on_turn(
        &self,
        attacker_id: CombatantID,
        attack_index: usize,
    ) -> Result<AttackDefinition, RuleViolation> {
        let active_turn: &TurnState = self.require_turn_to_act(attacker_id)?;
        let attack: AttackDefinition = self.require_ready_attack(attacker_id, attack_index)?;
        if active_turn.remaining_attacks().includes(&attack.name) {
            return Ok(attack);
        }
        if attack.cost != AttackCost::Action {
            if attack.cost == AttackCost::BonusActionAfterAttack && !active_turn.has_attacked() {
                return Err(RuleViolation::HasNotAttackedYet {
                    combatant_id: attacker_id,
                });
            }
            self.require_unused_bonus_action(attacker_id)?;
            return Ok(attack);
        }
        if active_turn.remaining_attacks().is_empty() {
            self.require_action(attacker_id)?;
        } else if !active_turn.remaining_attacks().includes(&attack.name) {
            return Err(RuleViolation::NotLeftInMultiattack {
                combatant_id: attacker_id,
                attack_index,
            });
        }
        Ok(attack)
    }

    pub(super) fn require_ready_attack(
        &self,
        attacker_id: CombatantID,
        attack_index: usize,
    ) -> Result<AttackDefinition, RuleViolation> {
        let attack: AttackDefinition = self
            .state
            .roster()
            .require_attack(attacker_id, attack_index)?;
        self.require_recharged(attacker_id, ActionOption::Attack { attack_index })?;
        Ok(attack)
    }

    pub(super) fn record_attack_use(
        &mut self,
        attacker_id: CombatantID,
        attack: &AttackDefinition,
    ) {
        let mut available_attacks: Multiattack =
            match self.state.turn_tracker().find_active_turn(attacker_id) {
                Some(active_turn) => active_turn.remaining_attacks().clone(),
                None => Multiattack::default(),
            };
        if attack.cost != AttackCost::Action && !available_attacks.includes(&attack.name) {
            self.record(BattleEvent::BonusActionUsed {
                combatant_id: attacker_id,
            });
            return;
        }
        if available_attacks.is_empty() {
            self.record(BattleEvent::ActionUsed {
                combatant_id: attacker_id,
            });
            available_attacks = self.state.roster()[attacker_id]
                .stat_block()
                .multiattack
                .clone();
        }
        if available_attacks.includes(&attack.name) {
            self.record(BattleEvent::MultiattackProgressed {
                combatant_id: attacker_id,
                remaining_attacks: available_attacks.after_attack_with(&attack.name),
            });
        }
    }

    pub(super) fn require_target_open_to_harm(
        &self,
        attacker_id: CombatantID,
        target_id: CombatantID,
    ) -> Result<(), RuleViolation> {
        self.require_target_not_dead(target_id)?;

        let attacker: &Combatant = self.state.roster().require(attacker_id)?;
        if attacker.conditions().is_charmed_by(target_id) {
            return Err(RuleViolation::CharmedByTarget {
                combatant_id: attacker_id,
                charmer_id: target_id,
            });
        }
        Ok(())
    }

    pub(super) fn require_target_not_dead(
        &self,
        target_id: CombatantID,
    ) -> Result<(), RuleViolation> {
        if self.state.roster().require(target_id)?.life_state() == LifeState::Dead {
            return Err(RuleViolation::TargetIsDead { target_id });
        }
        Ok(())
    }

    pub(super) fn require_target_in_reach(
        &self,
        attacker_id: CombatantID,
        target_id: CombatantID,
        attack: &AttackDefinition,
    ) -> Result<(), RuleViolation> {
        let distance_in_feet: u32 = self.state.distance_between(attacker_id, target_id);
        if !attack.range.can_reach(distance_in_feet) {
            return Err(RuleViolation::TargetOutOfRange {
                target_id,
                distance_in_feet,
                attack_range: attack.range,
            });
        }
        Ok(())
    }

    pub(super) fn make_attack(
        &mut self,
        attacker_id: CombatantID,
        target_id: CombatantID,
        attack_index: usize,
        attack: &AttackDefinition,
    ) {
        let attacker: &Combatant = &self.state.roster()[attacker_id];
        let prepared_attack: PreparedAttack = PreparedAttack {
            action_option: ActionOption::Attack { attack_index },
            range: attack.range,
            attack_bonus: attacker.attack_roll_bonus(attack, self.state.ruleset()),
            hit_effects: attack.hit_effects.clone(),
            miss_effects: attack.miss_effects.clone(),
        };
        self.make_attacks_in_a_row(attacker_id, &prepared_attack, &[target_id]);
    }

    pub(super) fn make_attacks_in_a_row(
        &mut self,
        attacker_id: CombatantID,
        prepared_attack: &PreparedAttack,
        target_ids: &[CombatantID],
    ) {
        for (target_position, target_id) in target_ids.iter().enumerate() {
            if self.state.roster()[*target_id].life_state() == LifeState::Dead {
                continue;
            }
            self.roll_attack(
                attacker_id,
                *target_id,
                prepared_attack,
                &target_ids[target_position + 1..],
            );
            if self.state.interrupted_action().is_some() {
                return;
            }
        }
    }

    fn roll_attack(
        &mut self,
        attacker_id: CombatantID,
        target_id: CombatantID,
        prepared_attack: &PreparedAttack,
        later_target_ids: &[CombatantID],
    ) {
        let attacker: &Combatant = &self.state.roster()[attacker_id];
        let is_attacker_hiding: bool = attacker.hiding_stealth_total().is_some();
        let helper_ids: Vec<CombatantID> =
            self.state.roster().helper_ids_for(attacker_id, target_id);
        let advantage_state: AdvantageState =
            self.attack_advantage_state(attacker_id, target_id, prepared_attack);

        let attack_roll: D20Roll = self.roll_d20_for(attacker_id, advantage_state);
        let roll_modifiers: Vec<RollModifier> =
            self.roll_modifiers_for(attacker_id, RollPurpose::Attack);
        let attack_total: i64 = i64::from(attack_roll.kept_die_result())
            + prepared_attack.attack_bonus
            + RollModifier::total_of(&roll_modifiers);
        let pending_attack: PendingAttack = PendingAttack {
            attacker_id,
            target_id,
            prepared_attack: prepared_attack.clone(),
            attack_roll,
            attack_total,
            parry_bonus: 0,
            later_target_ids: later_target_ids.to_vec(),
        };
        let outcome: AttackOutcome = self.outcome_of(&pending_attack);
        self.record(BattleEvent::AttackRolled {
            attacker_id,
            target_id,
            action_option: prepared_attack.action_option,
            distance_in_feet: self.state.distance_between(attacker_id, target_id),
            attack_roll,
            attack_bonus: prepared_attack.attack_bonus,
            roll_modifiers,
            attack_total,
            target_armor_class: self.state.roster()[target_id].armor_class(),
            outcome,
        });
        self.expend_if_it_recharges(attacker_id, prepared_attack.action_option);

        for helper_id in helper_ids {
            self.record(BattleEvent::HelpUsed {
                combatant_id: helper_id,
            });
        }
        if is_attacker_hiding {
            self.record(BattleEvent::HidingEnded {
                combatant_id: attacker_id,
            });
        }

        self.end_effects_when(attacker_id, EffectEndTrigger::TargetAttacks);
        self.end_effects_when(target_id, EffectEndTrigger::TargetIsAttacked);
        self.end_effects_of_source_when(
            target_id,
            attacker_id,
            EffectEndTrigger::TargetIsAttackedBySource,
        );

        if outcome == AttackOutcome::Miss {
            self.land_attack(&pending_attack, outcome);
            return;
        }
        let offers: Vec<ReactionOffer> = self.offers_to_answer_hit(&pending_attack);
        if offers.is_empty() {
            self.land_attack(&pending_attack, outcome);
            return;
        }
        self.record(BattleEvent::ActionInterrupted {
            pending_action: Box::new(PendingAction::Attack(pending_attack)),
            offers,
        });
    }

    pub(super) fn armor_class_against(&self, pending_attack: &PendingAttack) -> u32 {
        self.state.roster()[pending_attack.target_id].armor_class() + pending_attack.parry_bonus
    }

    pub(super) fn outcome_of(&self, pending_attack: &PendingAttack) -> AttackOutcome {
        let target: &Combatant = &self.state.roster()[pending_attack.target_id];
        let distance_in_feet: u32 = self
            .state
            .distance_between(pending_attack.attacker_id, pending_attack.target_id);
        let outcome: AttackOutcome = AttackOutcome::from_attack_roll(
            pending_attack.attack_roll,
            pending_attack.attack_total,
            self.armor_class_against(pending_attack),
            self.state.roster()[pending_attack.attacker_id]
                .lowest_critical_roll_with(pending_attack.prepared_attack.action_option),
        );
        if outcome == AttackOutcome::Hit
            && target.conditions().is_critically_hit_from(distance_in_feet)
        {
            return AttackOutcome::CriticalHit;
        }
        outcome
    }

    pub(super) fn land_attack(&mut self, pending_attack: &PendingAttack, outcome: AttackOutcome) {
        let effects: Vec<Effect> = match outcome {
            AttackOutcome::Miss => pending_attack.prepared_attack.miss_effects.clone(),
            AttackOutcome::Hit | AttackOutcome::CriticalHit => {
                self.effects_of_hit(pending_attack, outcome == AttackOutcome::CriticalHit)
            }
        };
        if effects.is_empty() {
            return;
        }

        let first_new_event_index: usize = self.event_log.len();
        self.apply_effects(
            &effects,
            EffectContext {
                source: EffectSource {
                    combatant_id: pending_attack.attacker_id,
                    action_option: pending_attack.prepared_attack.action_option,
                },
                target_id: pending_attack.target_id,
                had_advantage: pending_attack.attack_roll.advantage_state()
                    == AdvantageState::Advantage,
                is_critical_hit: outcome == AttackOutcome::CriticalHit,
                is_damage_halved: false,
                charged_distance_in_feet: self
                    .charged_distance_in_feet(pending_attack.attacker_id, pending_attack.target_id),
            },
        );
        self.test_concentration_after_damage_since(first_new_event_index);
        if outcome != AttackOutcome::Miss
            && let ActionOption::Attack { .. } = pending_attack.prepared_attack.action_option
        {
            self.end_effects_when(pending_attack.attacker_id, EffectEndTrigger::TargetHits);
            self.punish_touch(pending_attack);
        }
    }

    fn effects_of_hit(
        &mut self,
        pending_attack: &PendingAttack,
        is_critical_hit: bool,
    ) -> Vec<Effect> {
        let attacker_id: CombatantID = pending_attack.attacker_id;
        let mut effects: Vec<Effect> = pending_attack.prepared_attack.hit_effects.clone();
        if let ActionOption::Attack { attack_index } = pending_attack.prepared_attack.action_option
            && let Some(attack) = self.state.roster()[attacker_id]
                .attack(attack_index)
                .cloned()
        {
            let active_effects: &ActiveEffects = self.state.roster()[attacker_id].active_effects();
            let weapon_damage_bonus: u32 = active_effects.weapon_damage_bonus_with(&attack);
            let weapon_hit_effects: Vec<Effect> = active_effects.weapon_hit_effects_with(&attack);
            let additional_dice: u32 = if is_critical_hit {
                self.additional_critical_dice_with(attacker_id, &attack)
            } else {
                0
            };
            effects =
                Effect::with_first_damage_strengthened(&effects, 0, i64::from(weapon_damage_bonus));
            if let Some(damage_type) = Effect::first_damage_type_in(&effects)
                && let Some(die_sides) = Effect::first_damage_die_in(&effects)
                && additional_dice > 0
            {
                effects.push(Effect::RolledDamage {
                    damage_roll: self
                        .dice_roller
                        .roll(DiceExpression::of(additional_dice, die_sides)),
                    damage_type,
                });
            }
            effects.extend(weapon_hit_effects);
            effects.extend(self.sneak_attack_against(&attack, pending_attack));
            effects.extend(self.extra_damage_once_per_turn(&attack, pending_attack));
        }
        effects.extend(
            self.state.roster()[pending_attack.target_id]
                .active_effects()
                .extra_damage_from(attacker_id),
        );
        effects
    }

    fn attack_advantage_state(
        &self,
        attacker_id: CombatantID,
        target_id: CombatantID,
        prepared_attack: &PreparedAttack,
    ) -> AdvantageState {
        let ruleset: &dyn Ruleset = self.state.ruleset();
        let attacker: &Combatant = &self.state.roster()[attacker_id];
        let target: &Combatant = &self.state.roster()[target_id];
        let distance_in_feet: u32 = self.state.distance_between(attacker_id, target_id);
        let can_target_see_attacker: bool = target.can_see(attacker, ruleset);
        let attack: Option<&AttackDefinition> = match prepared_attack.action_option {
            ActionOption::Attack { attack_index } => attacker.attack(attack_index),
            _ => None,
        };
        let is_helped: bool = !self
            .state
            .roster()
            .helper_ids_for(attacker_id, target_id)
            .is_empty();

        let has_advantage: bool = !can_target_see_attacker
            || is_helped
            || target.active_effects().is_giving_attackers_advantage()
            || target.active_effects().is_giving_advantage_to(attacker_id)
            || attacker.active_effects().has_attack_advantage_with(attack)
            || (attacker.has_trait(CreatureTrait::BloodFrenzy)
                && target.hit_points().missing() > 0)
            || self.has_pack_tactics_against(attacker_id, target_id)
            || target.conditions().is_easier_to_hit(distance_in_feet);
        let has_disadvantage: bool = !attacker.can_see(target, ruleset)
            || self.is_attack_hindered(attacker_id, target_id, prepared_attack.range)
            || target.active_effects().has_any(|effect: &LastingEffect| {
                *effect == LastingEffect::AttackersHaveDisadvantage
            })
            || target.conditions().is_harder_to_hit(distance_in_feet)
            || (target.is_dodging() && can_target_see_attacker);
        let is_elusive: bool = target.has_trait(CreatureTrait::Elusive) && target.can_act();
        AdvantageState::from_circumstances(has_advantage && !is_elusive, has_disadvantage)
    }

    pub(super) fn is_attack_hindered(
        &self,
        attacker_id: CombatantID,
        target_id: CombatantID,
        attack_range: AttackRange,
    ) -> bool {
        let is_ranged_attack_with_enemy_nearby: bool = attack_range.is_ranged()
            && self.state.has_threatening_enemy_within(
                attacker_id,
                Battle::RANGED_ATTACK_NEARBY_ENEMY_DISTANCE_IN_FEET,
            );
        is_ranged_attack_with_enemy_nearby
            || attack_range
                .is_beyond_normal_range(self.state.distance_between(attacker_id, target_id))
            || self.state.roster()[attacker_id]
                .conditions()
                .is_hindered_attacking(target_id, self.state.ruleset())
            || self.state.roster()[attacker_id]
                .active_effects()
                .has_any(|effect: &LastingEffect| *effect == LastingEffect::AttackDisadvantage)
    }
}
