use crate::attacks::{AttackDefinition, AttackOutcome};
use crate::combat::{Battle, BattleEvent, RuleViolation, TurnState};
use crate::combatants::{Combatant, CombatantID, LifeState};
use crate::dice::{AdvantageState, D20Roll, DiceExpression, DiceRoll};

impl Battle {
    const RANGED_ATTACK_NEARBY_ENEMY_DISTANCE_IN_FEET: u32 = 5;

    pub(super) fn resolve_attack(
        &mut self,
        attacker_id: CombatantID,
        target_id: CombatantID,
        attack_index: usize,
    ) -> Result<(), RuleViolation> {
        let active_turn: TurnState = self.state.require_turn_of(attacker_id)?;
        if active_turn.has_used_action() {
            return Err(RuleViolation::ActionAlreadyUsed {
                combatant_id: attacker_id,
            });
        }

        let attack: AttackDefinition = self
            .state
            .roster()
            .require_attack(attacker_id, attack_index)?;
        let target: &Combatant = self.state.roster().require(target_id)?;
        if target.life_state() == LifeState::Dead {
            return Err(RuleViolation::TargetIsDead { target_id });
        }

        let distance_in_feet: u32 = self.state.distance_between(attacker_id, target_id);
        if !attack.range.can_reach(distance_in_feet) {
            return Err(RuleViolation::TargetOutOfRange {
                target_id,
                distance_in_feet,
                attack_range: attack.range,
            });
        }

        self.record(BattleEvent::ActionUsed {
            combatant_id: attacker_id,
        });
        self.make_attack(attacker_id, target_id, attack_index, &attack);
        self.settle_after_hit_point_changes();
        Ok(())
    }

    pub(super) fn make_attack(
        &mut self,
        attacker_id: CombatantID,
        target_id: CombatantID,
        attack_index: usize,
        attack: &AttackDefinition,
    ) {
        let attack_bonus: i64 = self.state.roster()[attacker_id].attack_bonus_for(attack);
        let target_armor_class: u32 = self.state.roster()[target_id].armor_class();
        let distance_in_feet: u32 = self.state.distance_between(attacker_id, target_id);

        let is_ranged_attack_with_enemy_nearby: bool = attack.range.is_ranged()
            && self.state.has_conscious_enemy_within(
                attacker_id,
                Battle::RANGED_ATTACK_NEARBY_ENEMY_DISTANCE_IN_FEET,
            );
        let has_disadvantage: bool = attack.range.is_beyond_normal_range(distance_in_feet)
            || is_ranged_attack_with_enemy_nearby;
        let advantage_state: AdvantageState =
            AdvantageState::from_circumstances(false, has_disadvantage);

        let attack_roll: D20Roll = self.dice_roller.roll_d20(advantage_state);
        let attack_total: i64 = i64::from(attack_roll.kept_die_result()) + attack_bonus;
        let outcome: AttackOutcome =
            AttackOutcome::from_attack_roll(attack_roll, attack_total, target_armor_class);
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

        let damage_expression: DiceExpression = match outcome {
            AttackOutcome::Miss => return,
            AttackOutcome::Hit => attack.damage,
            AttackOutcome::CriticalHit => attack.damage.with_doubled_dice(),
        };

        let damage_roll: DiceRoll = self.dice_roller.roll(damage_expression);
        let damage_amount: u32 = damage_roll.total_at_least_zero();
        self.deal_damage(
            target_id,
            Some(damage_roll),
            damage_amount,
            attack.damage_type,
            outcome == AttackOutcome::CriticalHit,
        );
    }
}
