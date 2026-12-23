use crate::attacks::{AttackBonus, DamageAdjustment, DamagePart, DamageType};
use crate::battlefields::Position;
use crate::combat::{Battle, BattleEvent, BattlePhase, RuleViolation, TurnSlot, TurnTracker};
use crate::combatants::{Combatant, CombatantID, LifeState};

impl Battle {
    pub(super) fn resolve_set_turn_order(
        &mut self,
        turn_order: Vec<TurnSlot>,
    ) -> Result<(), RuleViolation> {
        if self.state.phase() == BattlePhase::Setup {
            return Err(RuleViolation::BattleNotStarted);
        }

        TurnTracker::check_turn_order(&turn_order, self.state.roster())?;

        let current_slot_index: usize = self.state.turn_tracker().active_slot_index_in(&turn_order);
        let newly_joined_combatant_ids: Vec<CombatantID> = self
            .state
            .turn_tracker()
            .combatants_ready_to_join_slot(&turn_order[current_slot_index]);

        self.record(BattleEvent::TurnOrderSet {
            turn_order,
            current_slot_index,
        });

        if self.state.is_in_progress() {
            for combatant_id in newly_joined_combatant_ids {
                self.begin_turn(combatant_id);
            }
        }

        Ok(())
    }

    pub(super) fn resolve_place_combatant(
        &mut self,
        combatant_id: CombatantID,
        position: Position,
    ) -> Result<(), RuleViolation> {
        let combatant: &Combatant = self.state.roster().require(combatant_id)?;
        self.state
            .battlefield()
            .check_space(combatant.space_at(position))?;

        if self.state.is_move_interrupted(combatant_id) {
            self.record(BattleEvent::MoveStopped { combatant_id });
        }
        self.record(BattleEvent::CombatantPlaced {
            combatant_id,
            position,
        });
        self.release_grapples_out_of_reach_after_moving(combatant_id);
        self.update_areas_quietly();
        self.settle_interrupted_move();
        Ok(())
    }

    pub(super) fn resolve_dungeon_master_damage(
        &mut self,
        combatant_id: CombatantID,
        amount: u32,
        damage_type: DamageType,
    ) -> Result<(), RuleViolation> {
        let combatant: &Combatant = self.state.roster().require(combatant_id)?;
        if combatant.life_state() == LifeState::Dead {
            return Err(RuleViolation::TargetIsDead {
                target_id: combatant_id,
            });
        }

        let first_new_event_index: usize = self.event_log.len();
        self.deal_damage(
            combatant_id,
            vec![DamagePart {
                damage_type,
                damage_roll: None,
                is_halved_by_saving_throw: false,
                adjustment: DamageAdjustment::Unchanged,
                amount,
            }],
            false,
        );
        self.test_concentration_after_damage_since(first_new_event_index);
        self.settle_consequences();
        Ok(())
    }

    pub(super) fn resolve_restore_hit_points(
        &mut self,
        combatant_id: CombatantID,
        amount: u32,
    ) -> Result<(), RuleViolation> {
        let combatant: &Combatant = self.state.roster().require(combatant_id)?;
        if combatant.life_state() == LifeState::Dead {
            return Err(RuleViolation::CannotHealTheDead { combatant_id });
        }

        self.restore_hit_points(combatant_id, amount, None);
        Ok(())
    }

    pub(super) fn resolve_set_attack_bonus(
        &mut self,
        combatant_id: CombatantID,
        attack_index: usize,
        attack_bonus: AttackBonus,
    ) -> Result<(), RuleViolation> {
        self.state
            .roster()
            .require_attack(combatant_id, attack_index)?;

        self.record(BattleEvent::AttackBonusChanged {
            combatant_id,
            attack_index,
            attack_bonus,
        });
        Ok(())
    }
}
