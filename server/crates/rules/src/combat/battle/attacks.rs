use crate::actions::ActionOption;
use crate::attacks::{AttackDefinition, AttackOutcome, AttackRange, Multiattack};
use crate::combat::{Battle, BattleEvent, PreparedAttack, RuleViolation, TurnState};
use crate::combatants::{Combatant, CombatantID, LifeState};
use crate::dice::{AdvantageState, D20Roll};
use crate::effects::EffectContext;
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
        };
        self.roll_attack(attacker_id, target_id, &prepared_attack);
    }

    pub(super) fn roll_attack(
        &mut self,
        attacker_id: CombatantID,
        target_id: CombatantID,
        prepared_attack: &PreparedAttack,
    ) {
        let attacker: &Combatant = &self.state.roster()[attacker_id];
        let target: &Combatant = &self.state.roster()[target_id];
        let distance_in_feet: u32 = self.state.distance_between(attacker_id, target_id);
        let target_armor_class: u32 = target.armor_class();
        let is_every_hit_critical: bool =
            target.conditions().is_critically_hit_from(distance_in_feet);
        let is_attacker_hiding: bool = attacker.hiding_stealth_total().is_some();
        let helper_ids: Vec<CombatantID> =
            self.state.roster().helper_ids_for(attacker_id, target_id);
        let advantage_state: AdvantageState =
            self.attack_advantage_state(attacker_id, target_id, prepared_attack.range);

        let attack_roll: D20Roll = self.dice_roller.roll_d20(advantage_state);
        let attack_total: i64 =
            i64::from(attack_roll.kept_die_result()) + prepared_attack.attack_bonus;
        let mut outcome: AttackOutcome =
            AttackOutcome::from_attack_roll(attack_roll, attack_total, target_armor_class);
        if outcome == AttackOutcome::Hit && is_every_hit_critical {
            outcome = AttackOutcome::CriticalHit;
        }
        self.record(BattleEvent::AttackRolled {
            attacker_id,
            target_id,
            action_option: prepared_attack.action_option,
            distance_in_feet,
            attack_roll,
            attack_bonus: prepared_attack.attack_bonus,
            attack_total,
            target_armor_class,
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

        if outcome == AttackOutcome::Miss {
            return;
        }

        self.apply_effects(
            &prepared_attack.hit_effects,
            EffectContext {
                source_id: attacker_id,
                target_id,
                had_advantage: advantage_state == AdvantageState::Advantage,
                is_critical_hit: outcome == AttackOutcome::CriticalHit,
                is_damage_halved: false,
            },
        );
    }

    fn attack_advantage_state(
        &self,
        attacker_id: CombatantID,
        target_id: CombatantID,
        attack_range: AttackRange,
    ) -> AdvantageState {
        let ruleset: &dyn Ruleset = self.state.ruleset();
        let attacker: &Combatant = &self.state.roster()[attacker_id];
        let target: &Combatant = &self.state.roster()[target_id];
        let distance_in_feet: u32 = self.state.distance_between(attacker_id, target_id);
        let can_target_see_attacker: bool = target.can_see(attacker, ruleset);
        let is_helped: bool = !self
            .state
            .roster()
            .helper_ids_for(attacker_id, target_id)
            .is_empty();

        let has_advantage: bool = !can_target_see_attacker
            || is_helped
            || self.has_pack_tactics_against(attacker_id, target_id)
            || target.conditions().is_easier_to_hit(distance_in_feet);
        let has_disadvantage: bool = !attacker.can_see(target, ruleset)
            || self.is_attack_hindered(attacker_id, target_id, attack_range)
            || target.conditions().is_harder_to_hit(distance_in_feet)
            || (target.is_dodging() && can_target_see_attacker);
        AdvantageState::from_circumstances(has_advantage, has_disadvantage)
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
    }
}
