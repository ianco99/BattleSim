use crate::attacks::{AttackDefinition, AttackOutcome};
use crate::combat::{Battle, BattleEvent, RuleViolation};
use crate::combatants::{Combatant, CombatantID, LifeState};
use crate::dice::{AdvantageState, D20Roll, DiceExpression, DiceRoll};
use crate::rulesets::Ruleset;

impl Battle {
    const RANGED_ATTACK_NEARBY_ENEMY_DISTANCE_IN_FEET: u32 = 5;

    pub(super) fn resolve_attack(
        &mut self,
        attacker_id: CombatantID,
        target_id: CombatantID,
        attack_index: usize,
    ) -> Result<(), RuleViolation> {
        self.require_action(attacker_id)?;
        let attack: AttackDefinition =
            self.require_attack_on(attacker_id, target_id, attack_index)?;

        self.record(BattleEvent::ActionUsed {
            combatant_id: attacker_id,
        });
        self.make_attack(attacker_id, target_id, attack_index, &attack);
        self.settle_consequences();
        Ok(())
    }

    pub(super) fn require_attack_on(
        &self,
        attacker_id: CombatantID,
        target_id: CombatantID,
        attack_index: usize,
    ) -> Result<AttackDefinition, RuleViolation> {
        let attack: AttackDefinition = self
            .state
            .roster()
            .require_attack(attacker_id, attack_index)?;
        let target: &Combatant = self.state.roster().require(target_id)?;
        if target.life_state() == LifeState::Dead {
            return Err(RuleViolation::TargetIsDead { target_id });
        }

        let attacker: &Combatant = self.state.roster().require(attacker_id)?;
        if attacker.conditions().is_charmed_by(target_id) {
            return Err(RuleViolation::CharmedByTarget {
                combatant_id: attacker_id,
                charmer_id: target_id,
            });
        }

        let distance_in_feet: u32 = self.state.distance_between(attacker_id, target_id);
        if !attack.range.can_reach(distance_in_feet) {
            return Err(RuleViolation::TargetOutOfRange {
                target_id,
                distance_in_feet,
                attack_range: attack.range,
            });
        }

        Ok(attack)
    }

    pub(super) fn make_attack(
        &mut self,
        attacker_id: CombatantID,
        target_id: CombatantID,
        attack_index: usize,
        attack: &AttackDefinition,
    ) {
        let attacker: &Combatant = &self.state.roster()[attacker_id];
        let target: &Combatant = &self.state.roster()[target_id];
        let distance_in_feet: u32 = self.state.distance_between(attacker_id, target_id);
        let attack_bonus: i64 = attacker.attack_bonus_for(attack)
            - i64::from(attacker.d20_penalty(self.state.ruleset()));
        let target_armor_class: u32 = target.armor_class();
        let is_every_hit_critical: bool =
            target.conditions().is_critically_hit_from(distance_in_feet);
        let is_attacker_hiding: bool = attacker.hiding_stealth_total().is_some();
        let helper_ids: Vec<CombatantID> =
            self.state.roster().helper_ids_for(attacker_id, target_id);
        let advantage_state: AdvantageState =
            self.attack_advantage_state(attacker_id, target_id, attack);

        let attack_roll: D20Roll = self.dice_roller.roll_d20(advantage_state);
        let attack_total: i64 = i64::from(attack_roll.kept_die_result()) + attack_bonus;
        let mut outcome: AttackOutcome =
            AttackOutcome::from_attack_roll(attack_roll, attack_total, target_armor_class);
        if outcome == AttackOutcome::Hit && is_every_hit_critical {
            outcome = AttackOutcome::CriticalHit;
        }
        self.record(BattleEvent::AttackRolled {
            attacker_id,
            target_id,
            attack_index,
            distance_in_feet,
            attack_roll,
            attack_bonus,
            attack_total,
            target_armor_class,
            outcome,
        });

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

        let damage_expression: DiceExpression = match outcome {
            AttackOutcome::Miss => return,
            AttackOutcome::Hit => attack.damage,
            AttackOutcome::CriticalHit => attack.damage.with_doubled_dice(),
        };

        let damage_roll: DiceRoll = self.dice_roller.roll(damage_expression);
        let is_halved: bool = self.state.roster()[target_id]
            .conditions()
            .has_damage_resistance();
        let mut damage_amount: u32 = damage_roll.total_at_least_zero();
        if is_halved {
            damage_amount /= 2;
        }
        self.deal_damage(
            target_id,
            Some(damage_roll),
            damage_amount,
            attack.damage_type,
            outcome == AttackOutcome::CriticalHit,
            is_halved,
        );
    }

    fn attack_advantage_state(
        &self,
        attacker_id: CombatantID,
        target_id: CombatantID,
        attack: &AttackDefinition,
    ) -> AdvantageState {
        let ruleset: &dyn Ruleset = self.state.ruleset();
        let attacker: &Combatant = &self.state.roster()[attacker_id];
        let target: &Combatant = &self.state.roster()[target_id];
        let distance_in_feet: u32 = self.state.distance_between(attacker_id, target_id);
        let can_target_see_attacker: bool = target.can_see(attacker, ruleset);
        let is_ranged_attack_with_enemy_nearby: bool = attack.range.is_ranged()
            && self.state.has_threatening_enemy_within(
                attacker_id,
                Battle::RANGED_ATTACK_NEARBY_ENEMY_DISTANCE_IN_FEET,
            );
        let is_helped: bool = !self
            .state
            .roster()
            .helper_ids_for(attacker_id, target_id)
            .is_empty();

        let has_advantage: bool = !can_target_see_attacker
            || is_helped
            || target.conditions().is_easier_to_hit(distance_in_feet);
        let has_disadvantage: bool = !attacker.can_see(target, ruleset)
            || is_ranged_attack_with_enemy_nearby
            || attack.range.is_beyond_normal_range(distance_in_feet)
            || attacker
                .conditions()
                .is_hindered_attacking(target_id, ruleset)
            || target.conditions().is_harder_to_hit(distance_in_feet)
            || (target.is_dodging() && can_target_see_attacker);
        AdvantageState::from_circumstances(has_advantage, has_disadvantage)
    }
}
