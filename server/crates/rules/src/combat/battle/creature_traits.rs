use crate::attacks::{DamagePart, DamageType};
use crate::battlefields::Position;
use crate::combat::{Battle, BattleEvent, MovementSource, PlannedMove, RuleViolation};
use crate::combatants::{Ability, Combatant, CombatantID, CreatureTrait, LifeState, SavingThrow};

impl Battle {
    const PACK_TACTICS_DISTANCE_IN_FEET: u32 = 5;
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
            || amount < combatant.hit_points().current()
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
        )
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
            combatant.position(),
            self.state.roster()[target_id].position(),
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
