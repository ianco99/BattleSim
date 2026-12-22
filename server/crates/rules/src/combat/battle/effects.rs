use crate::attacks::{DamageAdjustment, DamagePart, DamageType};
use crate::combat::{Battle, BattleEvent};
use crate::combatants::{Combatant, CombatantID, LifeState, SavingThrow};
use crate::conditions::{Condition, ConditionDuration, ConditionKind};
use crate::dice::{AdvantageState, D20Roll, DiceExpression, DiceRoll};
use crate::effects::{Effect, EffectContext};
use crate::rulesets::Ruleset;

impl Battle {
    const DAMAGE_DIVISOR_AFTER_SAVING_THROW: u32 = 2;

    pub(super) fn apply_effects(&mut self, effects: &[Effect], context: EffectContext) {
        let applicable_effects: Vec<&Effect> =
            Effect::applicable_among(effects, &self.state.roster()[context.target_id], context);
        self.apply_damage_effects(&applicable_effects, context);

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
                ),
                Effect::Damage { .. } | Effect::OnlyIf { .. } => {}
            }
        }
    }

    pub(super) fn roll_saving_throw(
        &mut self,
        combatant_id: CombatantID,
        saving_throw: SavingThrow,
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
            - i64::from(combatant.d20_penalty(ruleset));
        let advantage_state: AdvantageState =
            combatant.saving_throw_advantage_state(saving_throw.ability, ruleset);
        let saving_throw_roll: D20Roll = self.dice_roller.roll_d20(advantage_state);
        let saving_throw_total: i64 =
            i64::from(saving_throw_roll.kept_die_result()) + saving_throw_bonus;
        let is_successful: bool = saving_throw_total >= i64::from(saving_throw.difficulty_class);

        self.record(BattleEvent::SavingThrowRolled {
            combatant_id,
            saving_throw,
            saving_throw_roll,
            saving_throw_bonus,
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
    ) {
        let is_successful: bool = self.roll_saving_throw(context.target_id, saving_throw);
        if !is_successful {
            self.apply_effects(failure_effects, context.after_saving_throw(false));
            return;
        }

        if is_damage_halved_on_success {
            let halved_context: EffectContext = context.after_saving_throw(true);
            let applicable_effects: Vec<&Effect> = Effect::applicable_among(
                failure_effects,
                &self.state.roster()[context.target_id],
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
        let condition: Condition = Condition::from_kind(condition_kind, context.source_id);
        if self.state.roster()[context.target_id].is_immune_to(condition) {
            self.record(BattleEvent::ConditionPrevented {
                combatant_id: context.target_id,
                condition,
            });
            return;
        }
        self.apply_condition(context.target_id, condition, duration);
    }

    fn apply_damage_effects(&mut self, effects: &[&Effect], context: EffectContext) {
        let mut damage_parts: Vec<DamagePart> = Vec::new();
        for effect in effects {
            if let Effect::Damage { dice, damage_type } = effect {
                let adjustment: DamageAdjustment =
                    self.state.roster()[context.target_id].damage_adjustment_for(*damage_type);
                damage_parts.push(self.roll_damage_part(*dice, *damage_type, adjustment, context));
            }
        }

        if !damage_parts.is_empty() {
            self.deal_damage(context.target_id, damage_parts, context.is_critical_hit);
        }
    }

    pub(super) fn roll_damage_part(
        &mut self,
        dice: DiceExpression,
        damage_type: DamageType,
        adjustment: DamageAdjustment,
        context: EffectContext,
    ) -> DamagePart {
        let rolled_dice: DiceExpression = if context.is_critical_hit {
            dice.with_doubled_dice()
        } else {
            dice
        };
        let damage_roll: DiceRoll = self.dice_roller.roll(rolled_dice);
        let mut amount: u32 = damage_roll.total_at_least_zero();
        if context.is_damage_halved {
            amount /= Battle::DAMAGE_DIVISOR_AFTER_SAVING_THROW;
        }

        DamagePart {
            damage_type,
            damage_roll: Some(damage_roll),
            is_halved_by_saving_throw: context.is_damage_halved,
            adjustment,
            amount: adjustment.adjusted_amount(amount),
        }
    }
}
