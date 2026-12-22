use crate::actions::ActionOption;
use crate::attacks::{AttackDefinition, AttackOutcome, DamagePart};
use crate::combat::{Battle, BattleEvent, RuleViolation};
use crate::combatants::{AbilityCheck, Combatant, CombatantID, ContestedCheck, Skill};
use crate::conditions::{ActiveCondition, Binding, Condition, ConditionEnding};
use crate::dice::{AdvantageState, D20Roll, DiceRoll};
use crate::effects::{Effect, EffectEndTrigger, RollModifier, RollPurpose};
use crate::rulesets::Ruleset;

impl Battle {
    pub(super) fn resolve_break_free(
        &mut self,
        combatant_id: CombatantID,
        condition: Condition,
    ) -> Result<(), RuleViolation> {
        self.require_action(combatant_id)?;
        let ending: ConditionEnding = self
            .require_active_condition(combatant_id, condition)?
            .ending()
            .clone();
        if let ConditionEnding::WhenEscaped { difficulty_class } = ending {
            self.record(BattleEvent::ActionUsed { combatant_id });
            self.escape_grapple(combatant_id, condition, difficulty_class);
            return Ok(());
        }
        let escape_check: AbilityCheck = match ending.escape_check() {
            Some(escape_check) => escape_check,
            None => {
                return Err(RuleViolation::NoEscapeCheck {
                    combatant_id,
                    condition,
                });
            }
        };

        let ruleset: &dyn Ruleset = self.state.ruleset();
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        let check_bonus: i64 = combatant
            .stat_block()
            .ability_scores
            .modifier(escape_check.ability)
            - i64::from(combatant.d20_penalty(ruleset));
        let advantage_state: AdvantageState = combatant.ability_check_advantage_state(ruleset);

        self.record(BattleEvent::ActionUsed { combatant_id });
        let check_roll: D20Roll = self.roll_d20_for(combatant_id, advantage_state);
        let check_total: i64 = i64::from(check_roll.kept_die_result()) + check_bonus;
        let is_successful: bool = check_total >= i64::from(escape_check.difficulty_class);
        self.record(BattleEvent::BreakFreeAttempted {
            combatant_id,
            condition,
            escape_check,
            check_roll,
            check_bonus,
            check_total,
            is_successful,
        });
        if is_successful {
            self.end_condition(combatant_id, condition);
        }
        Ok(())
    }

    pub(super) fn breaks_free_with(
        &mut self,
        combatant_id: CombatantID,
        condition: Condition,
        skill: Skill,
        difficulty_class: u32,
    ) -> bool {
        let check: ContestedCheck = self.roll_contested_check(combatant_id, skill);
        let is_successful: bool = check.check_total >= i64::from(difficulty_class);
        self.record(BattleEvent::BreakFreeAttempted {
            combatant_id,
            condition,
            escape_check: AbilityCheck {
                ability: skill.ability(),
                difficulty_class,
                skill: Some(skill),
            },
            check_roll: check.check_roll,
            check_bonus: check.check_bonus,
            check_total: check.check_total,
            is_successful,
        });
        is_successful
    }

    pub(super) fn resolve_attack_binding(
        &mut self,
        attacker_id: CombatantID,
        bound_combatant_id: CombatantID,
        condition: Condition,
        attack_index: usize,
    ) -> Result<(), RuleViolation> {
        let attack: AttackDefinition = self.require_attack_on_turn(attacker_id, attack_index)?;
        let binding: Binding = match self
            .require_active_condition(bound_combatant_id, condition)?
            .ending()
            .binding()
        {
            Some(binding) => binding.clone(),
            None => {
                return Err(RuleViolation::NoBindingToAttack {
                    combatant_id: bound_combatant_id,
                    condition,
                });
            }
        };
        self.require_target_in_reach(attacker_id, bound_combatant_id, &attack)?;

        self.record_attack_use(attacker_id, &attack);
        self.make_attack_on_binding(
            attacker_id,
            bound_combatant_id,
            condition,
            &binding,
            attack_index,
            &attack,
        );
        Ok(())
    }

    fn make_attack_on_binding(
        &mut self,
        attacker_id: CombatantID,
        bound_combatant_id: CombatantID,
        condition: Condition,
        binding: &Binding,
        attack_index: usize,
        attack: &AttackDefinition,
    ) {
        let attacker: &Combatant = &self.state.roster()[attacker_id];
        let attack_bonus: i64 = attacker.attack_roll_bonus(attack, self.state.ruleset());
        let is_attacker_hiding: bool = attacker.hiding_stealth_total().is_some();
        let has_disadvantage: bool = !attacker.has_sight()
            || self.is_attack_hindered(attacker_id, bound_combatant_id, attack.range);
        let advantage_state: AdvantageState =
            AdvantageState::from_circumstances(false, has_disadvantage);

        let attack_roll: D20Roll = self.roll_d20_for(attacker_id, advantage_state);
        let roll_modifiers: Vec<RollModifier> =
            self.roll_modifiers_for(attacker_id, RollPurpose::Attack);
        let attack_total: i64 = i64::from(attack_roll.kept_die_result())
            + attack_bonus
            + RollModifier::total_of(&roll_modifiers);
        let outcome: AttackOutcome = AttackOutcome::from_attack_roll(
            attack_roll,
            attack_total,
            binding.armor_class,
            AttackOutcome::USUAL_LOWEST_CRITICAL_ROLL,
        );
        self.record(BattleEvent::BindingAttackRolled {
            attacker_id,
            bound_combatant_id,
            binding_name: binding.name.clone(),
            attack_index,
            attack_roll,
            attack_bonus,
            roll_modifiers,
            attack_total,
            binding_armor_class: binding.armor_class,
            outcome,
        });
        self.expend_if_it_recharges(attacker_id, ActionOption::Attack { attack_index });
        if is_attacker_hiding {
            self.record(BattleEvent::HidingEnded {
                combatant_id: attacker_id,
            });
        }
        self.end_effects_when(attacker_id, EffectEndTrigger::TargetAttacks);
        if outcome == AttackOutcome::Miss {
            return;
        }

        self.damage_binding(
            bound_combatant_id,
            condition,
            binding,
            attack,
            outcome == AttackOutcome::CriticalHit,
        );
    }

    fn damage_binding(
        &mut self,
        bound_combatant_id: CombatantID,
        condition: Condition,
        binding: &Binding,
        attack: &AttackDefinition,
        is_critical_hit: bool,
    ) {
        let mut damage_parts: Vec<DamagePart> = Vec::new();
        for effect in &attack.hit_effects {
            if let Effect::Damage { dice, damage_type } = effect {
                let damage_roll: DiceRoll = self.roll_damage(*dice, is_critical_hit);
                damage_parts.push(DamagePart::from_roll(
                    damage_roll,
                    *damage_type,
                    binding
                        .damage_affinities
                        .adjustment_for(*damage_type, true, false),
                    false,
                ));
            }
        }
        if damage_parts.is_empty() {
            return;
        }

        let remaining_hit_points: u32 = binding
            .hit_points
            .saturating_sub(DamagePart::total_amount(&damage_parts));
        self.record(BattleEvent::BindingDamaged {
            bound_combatant_id,
            condition,
            binding_name: binding.name.clone(),
            damage_parts,
            remaining_hit_points,
        });
        if remaining_hit_points == 0 {
            self.end_condition(bound_combatant_id, condition);
        }
    }

    fn require_active_condition(
        &self,
        combatant_id: CombatantID,
        condition: Condition,
    ) -> Result<&ActiveCondition, RuleViolation> {
        let combatant: &Combatant = self.state.roster().require(combatant_id)?;
        match combatant.conditions().find_apart_from_effects(condition) {
            Some(active_condition) => Ok(active_condition),
            None => Err(RuleViolation::DoesNotHaveCondition {
                combatant_id,
                condition,
            }),
        }
    }
}
