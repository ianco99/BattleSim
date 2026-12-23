use crate::attacks::{DamageAdjustment, DamagePart, DamageType, Multiattack};
use crate::battlefields::{OccupiedSpace, Position};
use crate::combat::{Battle, BattleEvent};
use crate::combatants::{
    Ability, Combatant, CombatantID, CreatureTrait, HitPoints, LifeState, SavingThrow,
    SavingThrowThreat,
};
use crate::conditions::{ActiveCondition, Condition, ConditionDuration, ConditionKind};
use crate::dice::{AdvantageState, D20Roll, DiceExpression, DiceRoll};
use crate::effects::{Effect, EffectContext, EffectEndTrigger, RollModifier, RollPurpose};
use crate::rulesets::Ruleset;

impl Battle {
    const PUSH_STEP_IN_FEET: u32 = 5;

    pub(super) fn apply_effects(&mut self, effects: &[Effect], context: EffectContext) {
        self.apply_effects_after_damage(effects, context, &[]);
    }

    fn apply_effects_after_damage(
        &mut self,
        effects: &[Effect],
        context: EffectContext,
        earlier_damage_parts: &[DamagePart],
    ) {
        let applicable_effects: Vec<&Effect> = Effect::applicable_among(
            effects,
            &self.state.roster()[context.target_id],
            &self.state.roster()[context.source.combatant_id],
            context,
        );
        let mut damage_parts: Vec<DamagePart> =
            self.apply_damage_effects(&applicable_effects, context);
        damage_parts.extend_from_slice(earlier_damage_parts);

        for effect in applicable_effects {
            if self.state.roster()[context.target_id].life_state() == LifeState::Dead {
                return;
            }

            match effect {
                Effect::ApplyCondition {
                    condition,
                    duration,
                } => self.apply_condition_effect(*condition, duration, context),
                Effect::RequireSavingThrow {
                    saving_throw,
                    failure_effects,
                    is_damage_halved_on_success,
                } => self.apply_saving_throw_effect(
                    *saving_throw,
                    failure_effects,
                    *is_damage_halved_on_success,
                    context,
                    &damage_parts,
                ),
                Effect::Heal { dice } => {
                    let healing_roll: DiceRoll = self.dice_roller.roll(*dice);
                    self.restore_hit_points(
                        context.target_id,
                        healing_roll.total_at_least_zero(),
                        Some(healing_roll),
                    );
                }
                Effect::StartLastingEffects {
                    lasting_effect_group,
                } => {
                    self.start_effects_on(context.target_id, context.source, lasting_effect_group);
                }
                Effect::GrantTemporaryHitPoints { dice } => {
                    self.grant_temporary_hit_points(context.target_id, *dice);
                }
                Effect::IncreaseMaximumHitPoints { amount } => {
                    let hit_points: HitPoints = self.state.roster()[context.target_id].hit_points();
                    self.record(BattleEvent::MaximumHitPointsChanged {
                        combatant_id: context.target_id,
                        maximum_hit_points: hit_points.maximum().saturating_add(*amount),
                        remaining_hit_points: hit_points.current().saturating_add(*amount),
                    });
                }
                Effect::HealFromResource { resource } => {
                    self.heal_from_resource(context, resource);
                }
                Effect::EndCondition { condition } => {
                    self.end_conditions_of_kind(context.target_id, *condition);
                }
                Effect::EndFirstCondition { conditions } => {
                    self.end_first_condition_among(context.target_id, conditions);
                }
                Effect::Stabilize => self.stabilize(context.target_id),
                Effect::Die => self.kill_at_once(context.target_id),
                Effect::GrantAction => {
                    self.record(BattleEvent::ActionRegained {
                        combatant_id: context.target_id,
                    });
                }
                Effect::LoseAction => self.lose_action(context.target_id),
                Effect::LoseBonusAction => self.lose_bonus_action(context.target_id),
                Effect::LoseConcentration => self.end_concentration(context.target_id),
                Effect::TakeBasicAction { basic_action } => {
                    self.take_basic_action_for_free(context.target_id, *basic_action);
                }
                Effect::GrantAttacks { attack_name, count } => {
                    self.grant_attacks(context.target_id, attack_name, *count);
                }
                Effect::MakeAttack { attack_name } => {
                    self.make_named_attack(context, attack_name);
                }
                Effect::Push { distance_in_feet } => {
                    self.push(
                        context.target_id,
                        context.source.combatant_id,
                        *distance_in_feet,
                    );
                }
                Effect::Pull { distance_in_feet } => {
                    self.pull(
                        context.target_id,
                        context.source.combatant_id,
                        *distance_in_feet,
                    );
                }
                Effect::ReduceMaximumHitPointsByDamage { damage_type } => {
                    self.reduce_maximum_hit_points(
                        context.target_id,
                        DamagePart::amount_of(&damage_parts, *damage_type),
                    );
                }
                Effect::HealSourceByDamage {
                    damage_type,
                    is_halved,
                } => {
                    let damage_amount: u32 = DamagePart::amount_of(&damage_parts, *damage_type);
                    self.restore_hit_points(
                        context.source.combatant_id,
                        if *is_halved {
                            damage_amount / 2
                        } else {
                            damage_amount
                        },
                        None,
                    );
                }
                Effect::Damage { .. } | Effect::RolledDamage { .. } | Effect::OnlyIf { .. } => {}
            }
        }
    }

    fn lose_action(&mut self, combatant_id: CombatantID) {
        if let Some(active_turn) = self.state.turn_tracker().find_active_turn(combatant_id)
            && !active_turn.has_used_action()
        {
            self.record(BattleEvent::ActionLost { combatant_id });
        }
    }

    fn lose_bonus_action(&mut self, combatant_id: CombatantID) {
        if let Some(active_turn) = self.state.turn_tracker().find_active_turn(combatant_id)
            && !active_turn.has_used_bonus_action()
        {
            self.record(BattleEvent::BonusActionLost { combatant_id });
        }
    }

    fn reduce_maximum_hit_points(&mut self, combatant_id: CombatantID, amount: u32) {
        if amount == 0 {
            return;
        }
        let hit_points: HitPoints = self.state.roster()[combatant_id].hit_points();
        let maximum_hit_points: u32 = hit_points.maximum().saturating_sub(amount);
        self.record(BattleEvent::MaximumHitPointsChanged {
            combatant_id,
            maximum_hit_points,
            remaining_hit_points: hit_points.current().min(maximum_hit_points),
        });
        if maximum_hit_points == 0 {
            self.change_life_state(combatant_id, LifeState::Dead);
        }
    }

    fn grant_temporary_hit_points(&mut self, combatant_id: CombatantID, dice: DiceExpression) {
        let dice_roll: DiceRoll = self.dice_roller.roll(dice);
        let temporary_hit_points: u32 = self.state.roster()[combatant_id]
            .hit_points()
            .temporary()
            .max(dice_roll.total_at_least_zero());
        self.record(BattleEvent::TemporaryHitPointsGained {
            combatant_id,
            dice_roll,
            temporary_hit_points,
        });
    }

    fn heal_from_resource(&mut self, context: EffectContext, resource: &str) {
        let healer_id: CombatantID = context.source.combatant_id;
        let amount: u32 = self.state.roster()[context.target_id]
            .hit_points()
            .missing()
            .min(self.state.roster()[healer_id].resource_count(resource));
        self.spend_resource(healer_id, resource, amount);
        self.restore_hit_points(context.target_id, amount, None);
    }

    fn end_conditions_of_kind(&mut self, combatant_id: CombatantID, condition_kind: ConditionKind) {
        let active_conditions: Vec<ActiveCondition> = self.state.roster()[combatant_id]
            .conditions()
            .all()
            .to_vec();
        for active_condition in active_conditions {
            let condition: Condition = active_condition.condition();
            if condition.kind() == condition_kind
                && self.state.roster()[combatant_id]
                    .conditions()
                    .has(condition)
            {
                self.end_condition_and_its_effects(combatant_id, condition);
            }
        }
    }

    fn end_first_condition_among(
        &mut self,
        combatant_id: CombatantID,
        condition_kinds: &[ConditionKind],
    ) {
        for condition_kind in condition_kinds {
            if self.state.roster()[combatant_id]
                .conditions()
                .has_kind(*condition_kind)
            {
                self.end_conditions_of_kind(combatant_id, *condition_kind);
                return;
            }
        }
    }

    fn grant_attacks(&mut self, combatant_id: CombatantID, attack_name: &str, count: u32) {
        let remaining_attacks: Multiattack =
            match self.state.turn_tracker().find_active_turn(combatant_id) {
                Some(active_turn) => active_turn
                    .remaining_attacks()
                    .with_additional_attacks(attack_name, count),
                None => return,
            };
        self.record(BattleEvent::MultiattackProgressed {
            combatant_id,
            remaining_attacks,
        });
    }

    fn make_named_attack(&mut self, context: EffectContext, attack_name: &str) {
        let attacker_id: CombatantID = context.source.combatant_id;
        for (attack_index, attack) in self.state.roster()[attacker_id]
            .stat_block()
            .attacks
            .clone()
            .iter()
            .enumerate()
        {
            if attack.name == attack_name {
                self.make_attack(attacker_id, context.target_id, attack_index, attack);
                return;
            }
        }
    }

    pub(super) fn push(
        &mut self,
        combatant_id: CombatantID,
        pusher_id: CombatantID,
        distance_in_feet: u32,
    ) {
        let pusher_space: OccupiedSpace = self.state.roster()[pusher_id].space();
        let start: OccupiedSpace = self.state.roster()[combatant_id].space();
        let mut destination: OccupiedSpace = start;
        for _ in 0..distance_in_feet / Battle::PUSH_STEP_IN_FEET {
            let next_space: OccupiedSpace = destination.moved_to(
                self.state
                    .battlefield()
                    .step_away_from(pusher_space, destination),
            );
            if self
                .state
                .check_space_is_free(next_space, Some(combatant_id))
                .is_err()
            {
                break;
            }
            destination = next_space;
        }
        self.record_forced_movement(combatant_id, start, destination);
    }

    fn pull(&mut self, combatant_id: CombatantID, puller_id: CombatantID, distance_in_feet: u32) {
        let puller_position: Position = self.state.roster()[puller_id].position();
        let start: OccupiedSpace = self.state.roster()[combatant_id].space();
        let mut destination: OccupiedSpace = start;
        for step in self
            .state
            .battlefield()
            .steps_between(start.position(), puller_position)
        {
            let next_space: OccupiedSpace = start.moved_to(step);
            let is_too_far: bool = self
                .state
                .battlefield()
                .distance_in_feet(start.position(), step)
                > distance_in_feet;
            if is_too_far
                || self
                    .state
                    .check_space_is_free(next_space, Some(combatant_id))
                    .is_err()
            {
                break;
            }
            destination = next_space;
        }
        self.record_forced_movement(combatant_id, start, destination);
    }

    fn record_forced_movement(
        &mut self,
        combatant_id: CombatantID,
        start: OccupiedSpace,
        destination: OccupiedSpace,
    ) {
        if destination == start {
            return;
        }

        self.stop_interrupted_move_of(combatant_id);
        self.record(BattleEvent::CombatantPushed {
            combatant_id,
            destination: destination.position(),
        });
        self.release_grapples_out_of_reach_after_moving(combatant_id);
    }

    pub(super) fn teleport(&mut self, combatant_id: CombatantID, destination: Position) {
        self.stop_interrupted_move_of(combatant_id);
        self.record(BattleEvent::CombatantTeleported {
            combatant_id,
            destination,
        });
        self.release_grapples_out_of_reach_after_moving(combatant_id);
    }

    pub(super) fn stop_interrupted_move_of(&mut self, combatant_id: CombatantID) {
        if self.state.is_move_interrupted(combatant_id) {
            self.record(BattleEvent::MoveStopped { combatant_id });
        }
    }

    pub(super) fn roll_saving_throw(
        &mut self,
        combatant_id: CombatantID,
        saving_throw: SavingThrow,
        threat: &SavingThrowThreat,
    ) -> bool {
        self.succeeds_on_saving_throw(combatant_id, saving_throw, threat)
            || self.resists_legendarily(combatant_id, threat)
    }

    fn succeeds_on_saving_throw(
        &mut self,
        combatant_id: CombatantID,
        saving_throw: SavingThrow,
        threat: &SavingThrowThreat,
    ) -> bool {
        let ruleset: &dyn Ruleset = self.state.ruleset();
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        if combatant
            .conditions()
            .is_failing_saving_throws_with(saving_throw.ability)
        {
            self.record(BattleEvent::SavingThrowFailedAutomatically {
                combatant_id,
                saving_throw,
            });
            return false;
        }

        let saving_throw_bonus: i64 = combatant.saving_throw_bonus(saving_throw.ability)
            - i64::from(combatant.d20_penalty(ruleset))
            + i64::from(self.aura_bonus_to_saving_throws_of(combatant_id));
        let advantage_state: AdvantageState =
            combatant.saving_throw_advantage_state(saving_throw.ability, threat, ruleset);
        let saving_throw_roll: D20Roll = self.roll_d20_for(combatant_id, advantage_state);
        let roll_modifiers: Vec<RollModifier> =
            self.roll_modifiers_for(combatant_id, RollPurpose::SavingThrow);
        let saving_throw_total: i64 = i64::from(saving_throw_roll.kept_die_result())
            + saving_throw_bonus
            + RollModifier::total_of(&roll_modifiers);
        let is_successful: bool = saving_throw_total >= i64::from(saving_throw.difficulty_class);

        self.record(BattleEvent::SavingThrowRolled {
            combatant_id,
            saving_throw,
            saving_throw_roll,
            saving_throw_bonus,
            roll_modifiers,
            saving_throw_total,
            is_successful,
        });
        is_successful
    }

    fn apply_saving_throw_effect(
        &mut self,
        saving_throw: SavingThrow,
        failure_effects: &[Effect],
        is_damage_halved_on_success: bool,
        context: EffectContext,
        earlier_damage_parts: &[DamagePart],
    ) {
        let threat: SavingThrowThreat = SavingThrowThreat {
            is_magical: context.source.is_magical(),
            conditions: Effect::condition_kinds_in(failure_effects),
        };
        let is_successful: bool = self.roll_saving_throw(context.target_id, saving_throw, &threat);
        let target: &Combatant = &self.state.roster()[context.target_id];
        let is_evading: bool = is_damage_halved_on_success
            && saving_throw.ability == Ability::Dexterity
            && target.has_trait(CreatureTrait::Evasion)
            && target.can_act();
        if !is_successful {
            self.apply_effects_after_damage(
                failure_effects,
                context.after_saving_throw(is_evading),
                earlier_damage_parts,
            );
            return;
        }

        if is_damage_halved_on_success && !is_evading {
            let halved_context: EffectContext = context.after_saving_throw(true);
            let applicable_effects: Vec<&Effect> = Effect::applicable_among(
                failure_effects,
                &self.state.roster()[context.target_id],
                &self.state.roster()[context.source.combatant_id],
                halved_context,
            );
            self.apply_damage_effects(&applicable_effects, halved_context);
        }
    }

    fn apply_condition_effect(
        &mut self,
        condition_kind: ConditionKind,
        duration: &ConditionDuration,
        context: EffectContext,
    ) {
        let condition: Condition =
            Condition::from_kind(condition_kind, context.source.combatant_id);
        if self.state.roster()[context.target_id].is_immune_to(condition) {
            self.record(BattleEvent::ConditionPrevented {
                combatant_id: context.target_id,
                condition,
            });
            return;
        }
        self.apply_condition(
            context.target_id,
            condition,
            duration,
            context.source.combatant_id,
        );
    }

    fn apply_damage_effects(
        &mut self,
        effects: &[&Effect],
        context: EffectContext,
    ) -> Vec<DamagePart> {
        let is_from_nonmagical_attack: bool = context.source.action_option.is_attack()
            && !self.state.roster()[context.source.combatant_id].makes_magical_attacks();
        let mut damage_parts: Vec<DamagePart> = Vec::new();
        for effect in effects {
            let (damage_roll, damage_type): (DiceRoll, DamageType) = match effect {
                Effect::Damage { dice, damage_type } => (
                    self.roll_damage(*dice, context.is_critical_hit),
                    *damage_type,
                ),
                Effect::RolledDamage {
                    damage_roll,
                    damage_type,
                } => (damage_roll.clone(), *damage_type),
                _ => continue,
            };
            let adjustment: DamageAdjustment = self.state.roster()[context.target_id]
                .damage_adjustment_for(damage_type, is_from_nonmagical_attack);
            damage_parts.push(DamagePart::from_roll(
                damage_roll,
                damage_type,
                adjustment,
                context.is_damage_halved,
            ));
        }

        if damage_parts.is_empty() {
            return damage_parts;
        }

        let damage_amount: u32 = DamagePart::total_amount(&damage_parts);
        self.deal_damage(
            context.target_id,
            damage_parts.clone(),
            context.is_critical_hit,
        );
        if damage_amount > 0 {
            self.end_effects_when(
                context.source.combatant_id,
                EffectEndTrigger::TargetDealsDamage,
            );
        }
        damage_parts
    }

    pub(super) fn roll_damage(&mut self, dice: DiceExpression, is_critical_hit: bool) -> DiceRoll {
        if is_critical_hit {
            return self.dice_roller.roll(dice.with_doubled_dice());
        }
        self.dice_roller.roll(dice)
    }
}
