use crate::attacks::{DamageAdjustment, DamagePart, DamageType};
use crate::combat::{Battle, BattleEvent};
use crate::combatants::{Combatant, CombatantID, LifeState, SavingThrow};
use crate::conditions::{Condition, ConditionDuration, ConditionKind};
use crate::dice::{AdvantageState, D20Roll, DiceExpression, DiceRoll};
use crate::effects::{Effect, EffectContext};
use crate::rulesets::Ruleset;
use crate::spells::{SpellEndTrigger, SpellRollModifier};

impl Battle {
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
                Effect::Heal { dice } => {
                    let healing_roll: DiceRoll = self.dice_roller.roll(*dice);
                    self.restore_hit_points(
                        context.target_id,
                        healing_roll.total_at_least_zero(),
                        Some(healing_roll),
                    );
                }
                Effect::StartSpell { lasting_spell } => {
                    self.start_spell_on(context.target_id, context.source_id, lasting_spell);
                }
                Effect::Damage { .. } | Effect::RolledDamage { .. } | Effect::OnlyIf { .. } => {}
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
        let spell_modifiers: Vec<SpellRollModifier> = self.roll_spell_modifiers_for(combatant_id);
        let saving_throw_total: i64 = i64::from(saving_throw_roll.kept_die_result())
            + saving_throw_bonus
            + SpellRollModifier::total_of(&spell_modifiers);
        let is_successful: bool = saving_throw_total >= i64::from(saving_throw.difficulty_class);

        self.record(BattleEvent::SavingThrowRolled {
            combatant_id,
            saving_throw,
            saving_throw_roll,
            saving_throw_bonus,
            spell_modifiers,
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
            let adjustment: DamageAdjustment =
                self.state.roster()[context.target_id].damage_adjustment_for(damage_type);
            damage_parts.push(DamagePart::from_roll(
                damage_roll,
                damage_type,
                adjustment,
                context.is_damage_halved,
            ));
        }

        if damage_parts.is_empty() {
            return;
        }

        let damage_amount: u32 = DamagePart::total_amount(&damage_parts);
        self.deal_damage(context.target_id, damage_parts, context.is_critical_hit);
        if damage_amount > 0 {
            self.end_spells_when(context.source_id, SpellEndTrigger::TargetDealsDamage);
        }
    }

    pub(super) fn roll_damage(&mut self, dice: DiceExpression, is_critical_hit: bool) -> DiceRoll {
        if is_critical_hit {
            return self.dice_roller.roll(dice.with_doubled_dice());
        }
        self.dice_roller.roll(dice)
    }
}
