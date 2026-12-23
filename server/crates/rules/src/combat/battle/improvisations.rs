use crate::actions::ActionOption;
use crate::combat::{Battle, BattleEvent, RuleViolation};
use crate::combatants::{CheckKind, Combatant, CombatantID, SavingThrowThreat};
use crate::dice::{AdvantageState, D20Roll, DiceExpression, DiceRoll};
use crate::effects::{Effect, EffectContext, EffectSource, RollModifier, RollPurpose};
use crate::rulesets::Ruleset;

impl Battle {
    const MOST_DICE_AT_ONCE: u32 = 100;

    pub(super) fn resolve_improvise_effect(
        &mut self,
        name: String,
        source_id: Option<CombatantID>,
        target_ids: Vec<CombatantID>,
        effects: &[Effect],
    ) -> Result<(), RuleViolation> {
        if let Some(source_id) = source_id {
            self.require_present(source_id)?;
        }
        for target_id in &target_ids {
            self.require_present(*target_id)?;
        }
        if target_ids.is_empty() {
            return Err(RuleViolation::NoOneChosen);
        }

        self.record(BattleEvent::EffectImprovised {
            name,
            source_id,
            target_ids: target_ids.clone(),
        });
        let rolled_effects: Vec<Effect> =
            Effect::with_damage_rolled(effects, &mut self.dice_roller);
        let first_new_event_index: usize = self.event_log.len();
        for target_id in target_ids {
            self.apply_effects(
                &rolled_effects,
                EffectContext::from_source(
                    EffectSource {
                        combatant_id: source_id.unwrap_or(target_id),
                        action_option: ActionOption::Improvised,
                    },
                    target_id,
                ),
            );
        }
        self.test_concentration_after_damage_since(first_new_event_index);
        self.settle_consequences();
        Ok(())
    }

    pub(super) fn resolve_roll_checks(
        &mut self,
        combatant_ids: &[CombatantID],
        check: CheckKind,
        difficulty_class: Option<u32>,
    ) -> Result<(), RuleViolation> {
        for combatant_id in combatant_ids {
            self.require_present(*combatant_id)?;
        }
        if combatant_ids.is_empty() {
            return Err(RuleViolation::NoOneChosen);
        }

        for combatant_id in combatant_ids {
            self.roll_check(*combatant_id, check, difficulty_class);
        }
        Ok(())
    }

    pub(super) fn roll_check(
        &mut self,
        combatant_id: CombatantID,
        check: CheckKind,
        difficulty_class: Option<u32>,
    ) -> i64 {
        let ruleset: &dyn Ruleset = self.state.ruleset();
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        let (usual_bonus, advantage_state): (i64, AdvantageState) = match check {
            CheckKind::Ability { ability } => (
                combatant.stat_block().ability_scores.modifier(ability),
                combatant.ability_check_advantage_state(ruleset),
            ),
            CheckKind::Skill { skill } => (
                combatant.skill_bonus(skill),
                combatant.ability_check_advantage_state(ruleset),
            ),
            CheckKind::SavingThrow { ability } => (
                combatant.saving_throw_bonus(ability)
                    + i64::from(self.aura_bonus_to_saving_throws_of(combatant_id)),
                combatant.saving_throw_advantage_state(
                    ability,
                    &SavingThrowThreat::default(),
                    ruleset,
                ),
            ),
        };
        let check_bonus: i64 = usual_bonus - i64::from(combatant.d20_penalty(ruleset));
        let check_roll: D20Roll = self.roll_d20_for(combatant_id, advantage_state);
        let roll_modifiers: Vec<RollModifier> = match check {
            CheckKind::SavingThrow { .. } => {
                self.roll_modifiers_for(combatant_id, RollPurpose::SavingThrow)
            }
            CheckKind::Ability { .. } | CheckKind::Skill { .. } => Vec::new(),
        };
        let check_total: i64 = i64::from(check_roll.kept_die_result())
            + check_bonus
            + RollModifier::total_of(&roll_modifiers);
        self.record(BattleEvent::CheckRolled {
            combatant_id,
            check,
            check_roll,
            check_bonus,
            roll_modifiers,
            check_total,
            difficulty_class,
        });
        check_total
    }

    pub(super) fn resolve_roll_dice(
        &mut self,
        label: String,
        dice: DiceExpression,
    ) -> Result<(), RuleViolation> {
        if dice.dice_count() > Battle::MOST_DICE_AT_ONCE {
            return Err(RuleViolation::TooManyDice {
                maximum_count: Battle::MOST_DICE_AT_ONCE,
            });
        }

        let dice_roll: DiceRoll = self.dice_roller.roll(dice);
        self.record(BattleEvent::DiceRolled { label, dice_roll });
        Ok(())
    }
}
