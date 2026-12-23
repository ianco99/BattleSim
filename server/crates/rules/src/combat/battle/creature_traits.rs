use crate::attacks::{AttackDefinition, DamagePart, DamageType};
use crate::battlefields::Position;
use crate::combat::{
    Battle, BattleEvent, MovementSource, PendingAttack, PlannedMove, RuleViolation,
};
use crate::combatants::{
    Ability, Combatant, CombatantID, CreatureTrait, LifeState, SavingThrow, SavingThrowThreat,
};
use crate::dice::{AdvantageState, D20Roll};
use crate::effects::Effect;

impl Battle {
    const PACK_TACTICS_DISTANCE_IN_FEET: u32 = 5;
    pub(super) const STRAIGHT_FEET_PER_ROUNDED_FOOT: u32 = 10;
    const SNEAK_ATTACK_ALLY_DISTANCE_IN_FEET: u32 = 5;
    const UNDEAD_FORTITUDE_BASE_DIFFICULTY_CLASS: u32 = 5;
    pub(super) const HIT_POINTS_AFTER_UNDEAD_FORTITUDE: u32 = 1;

    pub(super) fn has_pack_tactics_against(
        &self,
        attacker_id: CombatantID,
        target_id: CombatantID,
    ) -> bool {
        self.state.roster()[attacker_id].has_trait(CreatureTrait::PackTactics)
            && self.state.has_ally_near_target(
                attacker_id,
                target_id,
                Battle::PACK_TACTICS_DISTANCE_IN_FEET,
            )
    }

    pub(super) fn withstands_with_undead_fortitude(
        &mut self,
        combatant_id: CombatantID,
        damage_parts: &[DamagePart],
        is_critical_hit: bool,
    ) -> bool {
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        let amount: u32 = DamagePart::total_amount(damage_parts);
        if !combatant.has_trait(CreatureTrait::UndeadFortitude)
            || combatant.life_state() != LifeState::Alive
            || combatant.hit_points().damage_beyond_temporary(amount)
                < combatant.hit_points().current()
            || is_critical_hit
            || DamagePart::includes_any(damage_parts, DamageType::Radiant)
        {
            return false;
        }

        self.record(BattleEvent::TraitUsed {
            combatant_id,
            creature_trait: CreatureTrait::UndeadFortitude,
        });
        self.roll_saving_throw(
            combatant_id,
            SavingThrow {
                ability: Ability::Constitution,
                difficulty_class: Battle::UNDEAD_FORTITUDE_BASE_DIFFICULTY_CLASS
                    .saturating_add(amount),
            },
            &SavingThrowThreat::default(),
        )
    }

    pub(super) fn withstands_with_relentless_endurance(
        &mut self,
        combatant_id: CombatantID,
        damage_parts: &[DamagePart],
    ) -> bool {
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        let amount: u32 = DamagePart::total_amount(damage_parts);
        let resource: String = CreatureTrait::RelentlessEndurance.to_string();
        if !combatant.has_trait(CreatureTrait::RelentlessEndurance)
            || combatant.resource_count(&resource) == 0
            || !matches!(
                combatant.life_state_after_damage(amount, false),
                LifeState::Dying { .. }
            )
            || combatant.is_down()
        {
            return false;
        }

        self.record(BattleEvent::TraitUsed {
            combatant_id,
            creature_trait: CreatureTrait::RelentlessEndurance,
        });
        self.spend_resource(combatant_id, &resource, 1);
        true
    }

    pub(super) fn regenerate(&mut self, combatant_id: CombatantID) {
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        if combatant.is_down()
            || combatant.is_regeneration_stopped()
            || combatant.hit_points().missing() == 0
        {
            return;
        }

        for creature_trait in combatant.stat_block().traits.clone() {
            if let CreatureTrait::Regeneration {
                amount,
                is_only_below_half,
                ..
            } = creature_trait
            {
                if is_only_below_half
                    && !self.state.roster()[combatant_id].hit_points().is_bloodied()
                {
                    return;
                }
                self.record(BattleEvent::TraitUsed {
                    combatant_id,
                    creature_trait,
                });
                self.restore_hit_points(combatant_id, amount, None);
                return;
            }
        }
    }

    pub(super) fn extra_damage_once_per_turn(
        &mut self,
        attack: &AttackDefinition,
        pending_attack: &PendingAttack,
    ) -> Vec<Effect> {
        let attacker_id: CombatantID = pending_attack.attacker_id;
        let is_target_wounded: bool = self.state.roster()[pending_attack.target_id]
            .hit_points()
            .missing()
            > 0;
        let is_ally_next_to_target: bool = self.state.has_ally_near_target(
            attacker_id,
            pending_attack.target_id,
            Battle::PACK_TACTICS_DISTANCE_IN_FEET,
        );
        let mut extra_damage: Vec<Effect> = Vec::new();
        for creature_trait in self.state.roster()[attacker_id].stat_block().traits.clone() {
            if let CreatureTrait::ExtraDamageOncePerTurn {
                dice,
                damage_type,
                is_target_wounded: has_to_be_wounded,
                is_ally_next_to_target: needs_ally,
                ..
            } = creature_trait.clone()
                && (is_target_wounded || !has_to_be_wounded)
                && (is_ally_next_to_target || !needs_ally)
                && !self.state.roster()[attacker_id].has_used_trait_this_turn(&creature_trait)
                && let Some(damage_type) =
                    damage_type.or(Effect::first_damage_type_in(&attack.hit_effects))
            {
                self.record(BattleEvent::TraitUsed {
                    combatant_id: attacker_id,
                    creature_trait,
                });
                extra_damage.push(Effect::Damage { dice, damage_type });
            }
        }
        extra_damage
    }

    pub(super) fn aura_bonus_to_saving_throws_of(&self, combatant_id: CombatantID) -> u32 {
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        let mut aura_bonus: u32 = 0;
        for ally in self.state.roster().combatants() {
            if ally.side_id() != combatant.side_id() || !ally.can_act() {
                continue;
            }
            for creature_trait in &ally.stat_block().traits {
                if let CreatureTrait::AuraOfProtection {
                    bonus,
                    radius_in_feet,
                } = creature_trait
                    && self.state.distance_between(ally.id(), combatant_id) <= *radius_in_feet
                {
                    aura_bonus = aura_bonus.max(*bonus);
                }
            }
        }
        aura_bonus
    }

    pub(super) fn roll_d20_for(
        &mut self,
        combatant_id: CombatantID,
        advantage_state: AdvantageState,
    ) -> D20Roll {
        let d20_roll: D20Roll = self.dice_roller.roll_d20(advantage_state);
        if !d20_roll.is_natural_one()
            || !self.state.roster()[combatant_id].has_trait(CreatureTrait::Lucky)
        {
            return d20_roll;
        }

        self.record(BattleEvent::TraitUsed {
            combatant_id,
            creature_trait: CreatureTrait::Lucky,
        });
        self.dice_roller.roll_d20(advantage_state)
    }

    pub(super) fn sneak_attack_against(
        &mut self,
        attack: &AttackDefinition,
        pending_attack: &PendingAttack,
    ) -> Option<Effect> {
        let attacker: &Combatant = &self.state.roster()[pending_attack.attacker_id];
        let advantage_state: AdvantageState = pending_attack.attack_roll.advantage_state();
        let is_target_exposed: bool = advantage_state == AdvantageState::Advantage
            || (advantage_state == AdvantageState::Normal
                && self.state.has_ally_near_target(
                    pending_attack.attacker_id,
                    pending_attack.target_id,
                    Battle::SNEAK_ATTACK_ALLY_DISTANCE_IN_FEET,
                ));
        let damage_type: DamageType = Effect::first_damage_type_in(&attack.hit_effects)?;
        if !attack.can_sneak_attack() || !is_target_exposed {
            return None;
        }

        for creature_trait in attacker.stat_block().traits.clone() {
            if let CreatureTrait::SneakAttack { dice } = creature_trait {
                if attacker.has_used_trait_this_turn(&creature_trait) {
                    return None;
                }
                self.record(BattleEvent::TraitUsed {
                    combatant_id: pending_attack.attacker_id,
                    creature_trait,
                });
                return Some(Effect::Damage { dice, damage_type });
            }
        }
        None
    }

    pub(super) fn additional_critical_dice_with(
        &self,
        attacker_id: CombatantID,
        attack: &AttackDefinition,
    ) -> u32 {
        if attack.range.is_ranged() {
            return 0;
        }
        let mut total_additional_dice: u32 = 0;
        for creature_trait in &self.state.roster()[attacker_id].stat_block().traits {
            if let CreatureTrait::BrutalCritical { additional_dice } = creature_trait {
                total_additional_dice += additional_dice;
            }
        }
        total_additional_dice
    }

    pub fn plan_aggressive_move(
        &self,
        combatant_id: CombatantID,
        target_id: CombatantID,
        waypoints: &[Position],
    ) -> Result<PlannedMove, RuleViolation> {
        self.require_unused_bonus_action(combatant_id)?;
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        if !combatant.has_trait(CreatureTrait::Aggressive) {
            return Err(RuleViolation::MissingTrait {
                combatant_id,
                creature_trait: CreatureTrait::Aggressive,
            });
        }
        self.require_living_enemy(combatant_id, target_id)?;
        self.require_target_in_sight(combatant_id, target_id)?;

        let planned_move: PlannedMove = self.plan_walk(
            combatant_id,
            waypoints,
            combatant.speed_in_feet(self.state.ruleset()),
        )?;
        let is_approaching: bool = planned_move.is_approaching(
            combatant.space(),
            self.state.roster()[target_id].space(),
            self.state.battlefield(),
        );
        if !is_approaching {
            return Err(RuleViolation::NotApproachingTarget {
                combatant_id,
                target_id,
            });
        }
        Ok(planned_move)
    }

    pub(super) fn resolve_move_aggressively(
        &mut self,
        combatant_id: CombatantID,
        target_id: CombatantID,
        waypoints: &[Position],
    ) -> Result<(), RuleViolation> {
        let planned_move: PlannedMove =
            self.plan_aggressive_move(combatant_id, target_id, waypoints)?;

        self.record(BattleEvent::BonusActionUsed { combatant_id });
        self.record(BattleEvent::TraitUsed {
            combatant_id,
            creature_trait: CreatureTrait::Aggressive,
        });
        self.walk(
            combatant_id,
            planned_move.steps(),
            0,
            MovementSource::SpecialMove,
        );
        Ok(())
    }
}
