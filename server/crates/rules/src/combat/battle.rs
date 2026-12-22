use std::collections::btree_map::Values;
use std::collections::{BTreeMap, BTreeSet};

use crate::actions::{ActionCost, BasicAction};
use crate::attacks::{AttackBonus, AttackDefinition, AttackOutcome, DamageType};
use crate::battlefields::{Battlefield, Position};
use crate::combat::{
    BattleEvent, BattlePhase, DungeonMasterCommand, InitiativeEntry, Intent, InterruptedMove,
    MoveStep, OpportunityAttackOffer, PlannedMove, RuleViolation, TurnSlot, TurnState,
};
use crate::combatants::{
    Combatant, CombatantID, DeathSavingThrowOutcome, HitPoints, LifeState, SideID, StatBlock,
};
use crate::dice::{AdvantageState, D20Roll, DiceExpression, DiceRoll, DiceRoller};
use crate::ruleset::Ruleset;

pub struct Battle {
    ruleset: Ruleset,
    battlefield: Box<dyn Battlefield>,
    dice_roller: DiceRoller,
    phase: BattlePhase,
    combatants_by_id: BTreeMap<CombatantID, Combatant>,
    next_combatant_id: u32,
    initiative_totals_by_combatant_id: BTreeMap<CombatantID, i64>,
    turn_order: Vec<TurnSlot>,
    current_slot_index: usize,
    round: u32,
    active_turns: Vec<TurnState>,
    combatants_with_a_turn_this_round: BTreeSet<CombatantID>,
    interrupted_move: Option<InterruptedMove>,
    event_log: Vec<BattleEvent>,
}

impl Battle {
    const MINIMUM_SIDES: usize = 2;
    const FIRST_ROUND: u32 = 1;
    const FIRST_SLOT_INDEX: usize = 0;
    const HIT_POINTS_REGAINED_ON_NATURAL_TWENTY: u32 = 1;
    const RANGED_ATTACK_NEARBY_ENEMY_DISTANCE_IN_FEET: u32 = 5;
    const UNKNOWN_COMBATANT_NAME: &str = "an unknown combatant";
    const UNKNOWN_ATTACK_NAME: &str = "an unknown attack";

    pub fn new(
        ruleset: Ruleset,
        battlefield: Box<dyn Battlefield>,
        dice_roller: DiceRoller,
    ) -> Battle {
        Battle {
            ruleset,
            battlefield,
            dice_roller,
            phase: BattlePhase::Setup,
            combatants_by_id: BTreeMap::new(),
            next_combatant_id: 0,
            initiative_totals_by_combatant_id: BTreeMap::new(),
            turn_order: Vec::new(),
            current_slot_index: Battle::FIRST_SLOT_INDEX,
            round: 0,
            active_turns: Vec::new(),
            combatants_with_a_turn_this_round: BTreeSet::new(),
            interrupted_move: None,
            event_log: Vec::new(),
        }
    }

    pub fn replay(
        ruleset: Ruleset,
        battlefield: Box<dyn Battlefield>,
        dice_roller: DiceRoller,
        events: &[BattleEvent],
    ) -> Battle {
        let mut battle: Battle = Battle::new(ruleset, battlefield, dice_roller);
        for event in events {
            battle.record(event.clone());
        }
        battle
    }

    pub fn ruleset(&self) -> Ruleset {
        self.ruleset
    }

    pub fn battlefield(&self) -> &dyn Battlefield {
        self.battlefield.as_ref()
    }

    pub fn phase(&self) -> BattlePhase {
        self.phase
    }

    pub fn round(&self) -> u32 {
        self.round
    }

    pub fn active_turns(&self) -> &[TurnState] {
        &self.active_turns
    }

    pub fn interrupted_move(&self) -> Option<&InterruptedMove> {
        self.interrupted_move.as_ref()
    }

    pub fn turn_order(&self) -> &[TurnSlot] {
        &self.turn_order
    }

    pub fn current_slot_index(&self) -> usize {
        self.current_slot_index
    }

    pub fn initiative_total(&self, combatant_id: CombatantID) -> Option<i64> {
        self.initiative_totals_by_combatant_id
            .get(&combatant_id)
            .copied()
    }

    pub fn event_log(&self) -> &[BattleEvent] {
        &self.event_log
    }

    pub fn combatant(&self, combatant_id: CombatantID) -> Option<&Combatant> {
        self.combatants_by_id.get(&combatant_id)
    }

    pub fn combatants(&self) -> Values<'_, CombatantID, Combatant> {
        self.combatants_by_id.values()
    }

    pub fn combatant_name(&self, combatant_id: CombatantID) -> &str {
        match self.combatants_by_id.get(&combatant_id) {
            Some(combatant) => combatant.name(),
            None => Battle::UNKNOWN_COMBATANT_NAME,
        }
    }

    pub fn attack_name(&self, combatant_id: CombatantID, attack_index: usize) -> &str {
        let combatant: &Combatant = match self.combatants_by_id.get(&combatant_id) {
            Some(combatant) => combatant,
            None => return Battle::UNKNOWN_ATTACK_NAME,
        };

        match combatant.attack(attack_index) {
            Some(attack) => &attack.name,
            None => Battle::UNKNOWN_ATTACK_NAME,
        }
    }

    pub fn add_combatant(
        &mut self,
        side_id: SideID,
        stat_block: StatBlock,
        position: Position,
    ) -> Result<CombatantID, RuleViolation> {
        if self.phase != BattlePhase::Setup {
            return Err(RuleViolation::BattleAlreadyStarted);
        }

        self.check_space_is_free(position, None)?;

        let combatant_id: CombatantID = CombatantID::new(self.next_combatant_id);
        self.record(BattleEvent::CombatantJoined {
            combatant_id,
            side_id,
            stat_block,
            position,
        });
        Ok(combatant_id)
    }

    pub fn start(&mut self) -> Result<Vec<BattleEvent>, RuleViolation> {
        if self.phase != BattlePhase::Setup {
            return Err(RuleViolation::BattleAlreadyStarted);
        }

        if self.sides_with_conscious_combatants().len() < Battle::MINIMUM_SIDES {
            return Err(RuleViolation::NotEnoughSides);
        }

        let first_new_event_index: usize = self.event_log.len();

        let mut initiative_entries: Vec<InitiativeEntry> = Vec::new();
        for combatant_id in self.combatant_ids() {
            let initiative_bonus: i64 = self.combatants_by_id[&combatant_id].initiative_bonus();
            let initiative_roll: D20Roll = self.dice_roller.roll_d20(AdvantageState::Normal);
            let initiative_total: i64 =
                i64::from(initiative_roll.kept_die_result()) + initiative_bonus;
            self.record(BattleEvent::InitiativeRolled {
                combatant_id,
                initiative_roll,
                initiative_bonus,
                initiative_total,
            });
            initiative_entries.push(InitiativeEntry {
                combatant_id,
                total: initiative_total,
                initiative_bonus,
            });
        }

        initiative_entries.sort_by(InitiativeEntry::compare_turn_order);
        let mut turn_order: Vec<TurnSlot> = Vec::new();
        for initiative_entry in &initiative_entries {
            turn_order.push(TurnSlot::single(initiative_entry.combatant_id));
        }

        self.record(BattleEvent::TurnOrderSet {
            turn_order,
            current_slot_index: Battle::FIRST_SLOT_INDEX,
        });
        self.record(BattleEvent::RoundStarted {
            round: Battle::FIRST_ROUND,
        });
        self.begin_turn_slot(Battle::FIRST_SLOT_INDEX);

        Ok(self.events_since(first_new_event_index))
    }

    pub fn submit(&mut self, intent: Intent) -> Result<Vec<BattleEvent>, RuleViolation> {
        let first_new_event_index: usize = self.event_log.len();

        match intent {
            Intent::Move {
                combatant_id,
                waypoints,
            } => self.resolve_move(combatant_id, &waypoints)?,
            Intent::Dash {
                combatant_id,
                action_cost,
            } => self.resolve_dash(combatant_id, action_cost)?,
            Intent::Disengage {
                combatant_id,
                action_cost,
            } => self.resolve_disengage(combatant_id, action_cost)?,
            Intent::Attack {
                attacker_id,
                target_id,
                attack_index,
            } => self.resolve_attack(attacker_id, target_id, attack_index)?,
            Intent::TakeOpportunityAttack {
                combatant_id,
                attack_index,
            } => self.resolve_opportunity_attack(combatant_id, attack_index)?,
            Intent::DeclineReaction { combatant_id } => {
                self.resolve_decline_reaction(combatant_id)?
            }
            Intent::EndTurn { combatant_id } => self.resolve_end_turn(combatant_id)?,
        }

        Ok(self.events_since(first_new_event_index))
    }

    pub fn submit_dungeon_master_command(
        &mut self,
        command: DungeonMasterCommand,
    ) -> Result<Vec<BattleEvent>, RuleViolation> {
        if let BattlePhase::Ended { .. } = self.phase {
            return Err(RuleViolation::BattleIsOver);
        }

        let first_new_event_index: usize = self.event_log.len();

        match command {
            DungeonMasterCommand::SetTurnOrder { turn_order } => {
                self.resolve_set_turn_order(turn_order)?
            }
            DungeonMasterCommand::PlaceCombatant {
                combatant_id,
                position,
            } => self.resolve_place_combatant(combatant_id, position)?,
            DungeonMasterCommand::DealDamage {
                combatant_id,
                amount,
                damage_type,
            } => self.resolve_dungeon_master_damage(combatant_id, amount, damage_type)?,
            DungeonMasterCommand::RestoreHitPoints {
                combatant_id,
                amount,
            } => self.resolve_restore_hit_points(combatant_id, amount)?,
            DungeonMasterCommand::SetAttackBonus {
                combatant_id,
                attack_index,
                attack_bonus,
            } => self.resolve_set_attack_bonus(combatant_id, attack_index, attack_bonus)?,
        }

        Ok(self.events_since(first_new_event_index))
    }

    pub fn plan_move(
        &self,
        combatant_id: CombatantID,
        waypoints: &[Position],
    ) -> Result<PlannedMove, RuleViolation> {
        let active_turn: TurnState = self.require_turn_of(combatant_id)?;
        let mover: &Combatant = &self.combatants_by_id[&combatant_id];

        let other_combatants: Vec<&Combatant> = self.combatants_other_than(combatant_id);

        let planned_move: PlannedMove = PlannedMove::through(
            mover,
            waypoints,
            &other_combatants,
            self.battlefield.as_ref(),
            self.ruleset,
        )?;
        self.check_space_is_free(planned_move.destination(), Some(combatant_id))?;

        if planned_move.movement_cost_in_feet() > active_turn.remaining_movement_in_feet() {
            return Err(RuleViolation::NotEnoughMovement {
                combatant_id,
                movement_cost_in_feet: planned_move.movement_cost_in_feet(),
                remaining_movement_in_feet: active_turn.remaining_movement_in_feet(),
            });
        }

        Ok(planned_move)
    }

    fn resolve_move(
        &mut self,
        combatant_id: CombatantID,
        waypoints: &[Position],
    ) -> Result<(), RuleViolation> {
        let planned_move: PlannedMove = self.plan_move(combatant_id, waypoints)?;
        self.walk(combatant_id, planned_move.steps(), 0);
        Ok(())
    }

    fn walk(&mut self, combatant_id: CombatantID, steps: &[MoveStep], answered_step_count: usize) {
        let mut position: Position = self.combatants_by_id[&combatant_id].position();
        for (step_index, step) in steps.iter().enumerate() {
            if step_index >= answered_step_count {
                let offers: Vec<OpportunityAttackOffer> =
                    self.opportunity_attack_offers(combatant_id, position, step.position());
                if !offers.is_empty() {
                    self.record_walked_steps(combatant_id, &steps[..step_index]);
                    self.record(BattleEvent::MoveInterrupted {
                        combatant_id,
                        remaining_steps: steps[step_index..].to_vec(),
                        offers,
                    });
                    return;
                }
            }

            position = step.position();
        }

        self.record_walked_steps(combatant_id, steps);
    }

    fn record_walked_steps(&mut self, combatant_id: CombatantID, steps: &[MoveStep]) {
        let (Some(last_step), Some(active_turn)) =
            (steps.last(), self.find_active_turn(combatant_id))
        else {
            return;
        };

        let mut path: Vec<Position> = Vec::new();
        let mut movement_cost_in_feet: u32 = 0;
        for step in steps {
            path.push(step.position());
            movement_cost_in_feet =
                movement_cost_in_feet.saturating_add(step.movement_cost_in_feet());
        }

        self.record(BattleEvent::CombatantMoved {
            combatant_id,
            path,
            destination: last_step.position(),
            movement_cost_in_feet,
            remaining_movement_in_feet: active_turn
                .remaining_movement_in_feet()
                .saturating_sub(movement_cost_in_feet),
        });
    }

    fn opportunity_attack_offers(
        &self,
        mover_id: CombatantID,
        from: Position,
        to: Position,
    ) -> Vec<OpportunityAttackOffer> {
        let mut offers: Vec<OpportunityAttackOffer> = Vec::new();
        for reactor in self.combatants_other_than(mover_id) {
            if let Some(offer) = self.opportunity_attack_offer(reactor.id(), mover_id, from, to) {
                offers.push(offer);
            }
        }
        offers
    }

    fn opportunity_attack_offer(
        &self,
        reactor_id: CombatantID,
        mover_id: CombatantID,
        from: Position,
        to: Position,
    ) -> Option<OpportunityAttackOffer> {
        let active_turn: TurnState = self.find_active_turn(mover_id)?;
        let mover: &Combatant = &self.combatants_by_id[&mover_id];
        let reactor: &Combatant = &self.combatants_by_id[&reactor_id];
        if active_turn.has_disengaged()
            || reactor.side_id() == mover.side_id()
            || !reactor.can_take_reaction()
        {
            return None;
        }

        let attack_indices: Vec<usize> = reactor.melee_attacks_losing_reach(
            self.battlefield.distance_in_feet(reactor.position(), from),
            self.battlefield.distance_in_feet(reactor.position(), to),
        );
        if attack_indices.is_empty() {
            return None;
        }

        Some(OpportunityAttackOffer::new(reactor_id, attack_indices))
    }

    fn settle_interrupted_move(&mut self) {
        let interrupted_move: InterruptedMove = match &self.interrupted_move {
            Some(interrupted_move) => interrupted_move.clone(),
            None => return,
        };
        let combatant_id: CombatantID = interrupted_move.combatant_id();

        if !self.is_conscious(combatant_id) {
            self.record(BattleEvent::MoveStopped { combatant_id });
            return;
        }

        let position: Position = self.combatants_by_id[&combatant_id].position();
        let next_position: Position = interrupted_move.remaining_steps()[0].position();
        let mut is_waiting_for_reaction: bool = false;
        for offer in interrupted_move.offers() {
            let reactor_id: CombatantID = offer.reactor_id();
            let can_still_react: bool = self
                .opportunity_attack_offer(reactor_id, combatant_id, position, next_position)
                .is_some();
            if can_still_react {
                is_waiting_for_reaction = true;
            } else {
                self.record(BattleEvent::ReactionOfferWithdrawn {
                    combatant_id: reactor_id,
                });
            }
        }
        if is_waiting_for_reaction {
            return;
        }

        if !self.is_path_clear(combatant_id, interrupted_move.remaining_steps()) {
            self.record(BattleEvent::MoveStopped { combatant_id });
            return;
        }

        self.record(BattleEvent::MoveResumed { combatant_id });
        self.walk(combatant_id, interrupted_move.remaining_steps(), 1);
    }

    fn is_path_clear(&self, combatant_id: CombatantID, steps: &[MoveStep]) -> bool {
        let mover: &Combatant = &self.combatants_by_id[&combatant_id];
        let other_combatants: Vec<&Combatant> = self.combatants_other_than(combatant_id);
        for step in steps {
            let is_passable: bool = PlannedMove::check_is_passable(
                step.position(),
                mover,
                &other_combatants,
                self.battlefield.as_ref(),
                self.ruleset,
            )
            .is_ok();
            if !is_passable {
                return false;
            }
        }

        match steps.last() {
            Some(last_step) => self
                .check_space_is_free(last_step.position(), Some(combatant_id))
                .is_ok(),
            None => true,
        }
    }

    fn resolve_opportunity_attack(
        &mut self,
        combatant_id: CombatantID,
        attack_index: usize,
    ) -> Result<(), RuleViolation> {
        let interrupted_move: &InterruptedMove = self.require_reaction_offer(combatant_id)?;
        let target_id: CombatantID = interrupted_move.combatant_id();
        let is_attack_offered: bool = match interrupted_move.offer_to(combatant_id) {
            Some(offer) => offer.includes_attack(attack_index),
            None => false,
        };
        if !is_attack_offered {
            return Err(RuleViolation::AttackNotOffered {
                combatant_id,
                attack_index,
            });
        }
        let attack: AttackDefinition = self.require_attack(combatant_id, attack_index)?;

        self.record(BattleEvent::ReactionUsed { combatant_id });
        self.make_attack(combatant_id, target_id, attack_index, &attack);
        self.settle_after_hit_point_changes();
        Ok(())
    }

    fn resolve_decline_reaction(&mut self, combatant_id: CombatantID) -> Result<(), RuleViolation> {
        self.require_reaction_offer(combatant_id)?;

        self.record(BattleEvent::ReactionDeclined { combatant_id });
        self.settle_interrupted_move();
        Ok(())
    }

    fn resolve_dash(
        &mut self,
        combatant_id: CombatantID,
        action_cost: ActionCost,
    ) -> Result<(), RuleViolation> {
        let active_turn: TurnState =
            self.require_basic_action(combatant_id, BasicAction::Dash, action_cost)?;
        let extra_movement_in_feet: u32 = self.combatants_by_id[&combatant_id].speed_in_feet();

        self.record_action_cost(combatant_id, action_cost);
        self.record(BattleEvent::Dashed {
            combatant_id,
            extra_movement_in_feet,
            remaining_movement_in_feet: active_turn
                .remaining_movement_in_feet()
                .saturating_add(extra_movement_in_feet),
        });
        Ok(())
    }

    fn resolve_disengage(
        &mut self,
        combatant_id: CombatantID,
        action_cost: ActionCost,
    ) -> Result<(), RuleViolation> {
        self.require_basic_action(combatant_id, BasicAction::Disengage, action_cost)?;

        self.record_action_cost(combatant_id, action_cost);
        self.record(BattleEvent::Disengaged { combatant_id });
        Ok(())
    }

    fn record_action_cost(&mut self, combatant_id: CombatantID, action_cost: ActionCost) {
        match action_cost {
            ActionCost::Action => self.record(BattleEvent::ActionUsed { combatant_id }),
            ActionCost::BonusAction => self.record(BattleEvent::BonusActionUsed { combatant_id }),
        }
    }

    fn resolve_attack(
        &mut self,
        attacker_id: CombatantID,
        target_id: CombatantID,
        attack_index: usize,
    ) -> Result<(), RuleViolation> {
        let active_turn: TurnState = self.require_turn_of(attacker_id)?;
        if active_turn.has_used_action() {
            return Err(RuleViolation::ActionAlreadyUsed {
                combatant_id: attacker_id,
            });
        }

        let attack: AttackDefinition = self.require_attack(attacker_id, attack_index)?;
        let target: &Combatant = self.require_combatant(target_id)?;
        if target.life_state() == LifeState::Dead {
            return Err(RuleViolation::TargetIsDead { target_id });
        }

        let distance_in_feet: u32 = self.distance_between(attacker_id, target_id);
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

    fn make_attack(
        &mut self,
        attacker_id: CombatantID,
        target_id: CombatantID,
        attack_index: usize,
        attack: &AttackDefinition,
    ) {
        let attack_bonus: i64 = self.combatants_by_id[&attacker_id].attack_bonus_for(attack);
        let target_armor_class: u32 = self.combatants_by_id[&target_id].armor_class();
        let distance_in_feet: u32 = self.distance_between(attacker_id, target_id);

        let is_ranged_attack_with_enemy_nearby: bool = attack.range.is_ranged()
            && self.has_conscious_enemy_within(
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

    fn resolve_end_turn(&mut self, combatant_id: CombatantID) -> Result<(), RuleViolation> {
        self.require_turn_of(combatant_id)?;

        self.record(BattleEvent::TurnEnded { combatant_id });
        if self.active_turns.is_empty() {
            self.advance_to_next_turn_slot();
        }
        Ok(())
    }

    fn resolve_set_turn_order(&mut self, turn_order: Vec<TurnSlot>) -> Result<(), RuleViolation> {
        if self.phase == BattlePhase::Setup {
            return Err(RuleViolation::BattleNotStarted);
        }

        let mut listed_combatant_ids: BTreeSet<CombatantID> = BTreeSet::new();
        for turn_slot in &turn_order {
            if turn_slot.combatant_ids().is_empty() {
                return Err(RuleViolation::TurnOrderHasEmptySlot);
            }

            for combatant_id in turn_slot.combatant_ids() {
                self.require_combatant(*combatant_id)?;
                if !listed_combatant_ids.insert(*combatant_id) {
                    return Err(RuleViolation::TurnOrderRepeatsCombatant {
                        combatant_id: *combatant_id,
                    });
                }
            }
        }

        for combatant_id in self.combatants_by_id.keys() {
            if !listed_combatant_ids.contains(combatant_id) {
                return Err(RuleViolation::TurnOrderMissesCombatant {
                    combatant_id: *combatant_id,
                });
            }
        }

        let mut current_slot_index: usize = Battle::FIRST_SLOT_INDEX;
        if let Some(active_turn) = self.active_turns.first() {
            for (slot_index, turn_slot) in turn_order.iter().enumerate() {
                if turn_slot.contains(active_turn.combatant_id()) {
                    current_slot_index = slot_index;
                }
            }
        }

        let newly_joined_combatant_ids: Vec<CombatantID> =
            self.combatants_ready_to_join_slot(&turn_order[current_slot_index]);

        self.record(BattleEvent::TurnOrderSet {
            turn_order,
            current_slot_index,
        });

        for combatant_id in newly_joined_combatant_ids {
            self.begin_turn(combatant_id);
        }

        Ok(())
    }

    fn resolve_place_combatant(
        &mut self,
        combatant_id: CombatantID,
        position: Position,
    ) -> Result<(), RuleViolation> {
        self.require_combatant(combatant_id)?;
        self.check_space_is_free(position, Some(combatant_id))?;

        if self.is_move_interrupted(combatant_id) {
            self.record(BattleEvent::MoveStopped { combatant_id });
        }
        self.record(BattleEvent::CombatantPlaced {
            combatant_id,
            position,
        });
        self.settle_interrupted_move();
        Ok(())
    }

    fn resolve_dungeon_master_damage(
        &mut self,
        combatant_id: CombatantID,
        amount: u32,
        damage_type: DamageType,
    ) -> Result<(), RuleViolation> {
        let combatant: &Combatant = self.require_combatant(combatant_id)?;
        if combatant.life_state() == LifeState::Dead {
            return Err(RuleViolation::TargetIsDead {
                target_id: combatant_id,
            });
        }

        self.deal_damage(combatant_id, None, amount, damage_type, false);
        self.settle_after_hit_point_changes();
        Ok(())
    }

    fn resolve_restore_hit_points(
        &mut self,
        combatant_id: CombatantID,
        amount: u32,
    ) -> Result<(), RuleViolation> {
        let combatant: &Combatant = self.require_combatant(combatant_id)?;
        if combatant.life_state() == LifeState::Dead {
            return Err(RuleViolation::CannotHealTheDead { combatant_id });
        }

        self.restore_hit_points(combatant_id, amount);
        Ok(())
    }

    fn resolve_set_attack_bonus(
        &mut self,
        combatant_id: CombatantID,
        attack_index: usize,
        attack_bonus: AttackBonus,
    ) -> Result<(), RuleViolation> {
        self.require_attack(combatant_id, attack_index)?;

        self.record(BattleEvent::AttackBonusChanged {
            combatant_id,
            attack_index,
            attack_bonus,
        });
        Ok(())
    }

    fn deal_damage(
        &mut self,
        target_id: CombatantID,
        damage_roll: Option<DiceRoll>,
        amount: u32,
        damage_type: DamageType,
        is_critical_hit: bool,
    ) {
        let target: &Combatant = &self.combatants_by_id[&target_id];
        let life_state_before: LifeState = target.life_state();
        let life_state_after: LifeState = target.life_state_after_damage(amount, is_critical_hit);
        let hit_points_after: HitPoints = target.hit_points().after_damage(amount);

        self.record(BattleEvent::DamageDealt {
            target_id,
            damage_roll,
            damage_type,
            amount,
            remaining_hit_points: hit_points_after.current(),
        });

        if life_state_after != life_state_before {
            self.record(BattleEvent::LifeStateChanged {
                combatant_id: target_id,
                life_state: life_state_after,
            });
        }
    }

    fn restore_hit_points(&mut self, combatant_id: CombatantID, amount: u32) {
        let combatant: &Combatant = &self.combatants_by_id[&combatant_id];
        let life_state_before: LifeState = combatant.life_state();
        let life_state_after: LifeState = combatant.life_state_after_healing(amount);
        let hit_points_after: HitPoints = combatant.hit_points().after_healing(amount);

        self.record(BattleEvent::HitPointsRestored {
            combatant_id,
            amount,
            remaining_hit_points: hit_points_after.current(),
        });

        if life_state_after != life_state_before {
            self.record(BattleEvent::LifeStateChanged {
                combatant_id,
                life_state: life_state_after,
            });
        }
    }

    fn resolve_death_saving_throw(&mut self, combatant_id: CombatantID) {
        let death_saving_throw_roll: D20Roll = self.dice_roller.roll_d20(AdvantageState::Normal);
        let outcome: DeathSavingThrowOutcome =
            DeathSavingThrowOutcome::from_roll(death_saving_throw_roll);
        self.record(BattleEvent::DeathSavingThrowRolled {
            combatant_id,
            death_saving_throw_roll,
            outcome,
        });

        if outcome == DeathSavingThrowOutcome::RegainOneHitPoint {
            self.restore_hit_points(combatant_id, Battle::HIT_POINTS_REGAINED_ON_NATURAL_TWENTY);
            return;
        }

        let life_state_after: LifeState = self.combatants_by_id[&combatant_id]
            .life_state()
            .after_death_saving_throw(outcome);
        self.record(BattleEvent::LifeStateChanged {
            combatant_id,
            life_state: life_state_after,
        });
    }

    fn settle_after_hit_point_changes(&mut self) {
        if self.phase != BattlePhase::InProgress {
            return;
        }

        self.end_battle_if_one_side_remains();
        if self.phase != BattlePhase::InProgress {
            return;
        }

        self.settle_interrupted_move();

        let mut combatant_ids_that_can_no_longer_act: Vec<CombatantID> = Vec::new();
        for active_turn in &self.active_turns {
            if !self.is_conscious(active_turn.combatant_id()) {
                combatant_ids_that_can_no_longer_act.push(active_turn.combatant_id());
            }
        }

        if combatant_ids_that_can_no_longer_act.is_empty() {
            return;
        }

        for combatant_id in combatant_ids_that_can_no_longer_act {
            self.record(BattleEvent::TurnEnded { combatant_id });
        }

        if self.active_turns.is_empty() {
            self.advance_to_next_turn_slot();
        }
    }

    fn advance_to_next_turn_slot(&mut self) {
        let slot_count: usize = self.turn_order.len();

        for _ in 0..=slot_count {
            let mut next_slot_index: usize = self.current_slot_index + 1;
            if next_slot_index >= slot_count {
                next_slot_index = Battle::FIRST_SLOT_INDEX;
                self.record(BattleEvent::RoundStarted {
                    round: self.round + 1,
                });
            }

            self.begin_turn_slot(next_slot_index);
            if !self.active_turns.is_empty() || self.phase != BattlePhase::InProgress {
                return;
            }
        }
    }

    fn begin_turn_slot(&mut self, slot_index: usize) {
        let combatant_ids: Vec<CombatantID> = self.turn_order[slot_index].combatant_ids().to_vec();
        self.record(BattleEvent::TurnSlotStarted {
            slot_index,
            combatant_ids: combatant_ids.clone(),
        });

        for combatant_id in combatant_ids {
            self.begin_turn(combatant_id);
        }
    }

    fn begin_turn(&mut self, combatant_id: CombatantID) {
        let combatant: &Combatant = match self.combatants_by_id.get(&combatant_id) {
            Some(combatant) => combatant,
            None => return,
        };
        let life_state: LifeState = combatant.life_state();
        let movement_in_feet: u32 = combatant.speed_in_feet();

        if combatant.has_used_reaction() && life_state != LifeState::Dead {
            self.record(BattleEvent::ReactionRegained { combatant_id });
        }

        match life_state {
            LifeState::Conscious => self.record(BattleEvent::TurnStarted {
                combatant_id,
                movement_in_feet,
            }),
            LifeState::Dying { .. } => {
                self.record(BattleEvent::TurnStarted {
                    combatant_id,
                    movement_in_feet,
                });
                self.resolve_death_saving_throw(combatant_id);
                if !self.is_conscious(combatant_id) {
                    self.record(BattleEvent::TurnEnded { combatant_id });
                }
            }
            LifeState::Stable | LifeState::Dead => {}
        }
    }

    fn combatants_ready_to_join_slot(&self, turn_slot: &TurnSlot) -> Vec<CombatantID> {
        let mut combatant_ids_ready_to_join: Vec<CombatantID> = Vec::new();
        for combatant_id in turn_slot.combatant_ids() {
            let has_turn_now: bool = self.find_active_turn(*combatant_id).is_some();
            let has_had_turn_this_round: bool = self
                .combatants_with_a_turn_this_round
                .contains(combatant_id);
            if !has_turn_now && !has_had_turn_this_round {
                combatant_ids_ready_to_join.push(*combatant_id);
            }
        }
        combatant_ids_ready_to_join
    }

    fn end_battle_if_one_side_remains(&mut self) {
        let sides_still_standing: BTreeSet<SideID> = self.sides_with_conscious_combatants();
        if sides_still_standing.len() >= Battle::MINIMUM_SIDES {
            return;
        }

        let winning_side_id: Option<SideID> = sides_still_standing.first().copied();
        self.record(BattleEvent::BattleEnded { winning_side_id });
    }

    fn require_battle_in_progress(&self) -> Result<(), RuleViolation> {
        match self.phase {
            BattlePhase::Setup => Err(RuleViolation::BattleNotStarted),
            BattlePhase::Ended { .. } => Err(RuleViolation::BattleIsOver),
            BattlePhase::InProgress => Ok(()),
        }
    }

    fn require_turn_of(&self, combatant_id: CombatantID) -> Result<TurnState, RuleViolation> {
        self.require_battle_in_progress()?;
        self.require_combatant(combatant_id)?;

        let active_turn: TurnState = match self.find_active_turn(combatant_id) {
            Some(active_turn) => active_turn,
            None => return Err(RuleViolation::NotThisCombatantsTurn { combatant_id }),
        };

        if let Some(interrupted_move) = &self.interrupted_move
            && let Some(offer) = interrupted_move.offers().first()
        {
            return Err(RuleViolation::WaitingForReaction {
                reactor_id: offer.reactor_id(),
            });
        }

        Ok(active_turn)
    }

    fn require_basic_action(
        &self,
        combatant_id: CombatantID,
        basic_action: BasicAction,
        action_cost: ActionCost,
    ) -> Result<TurnState, RuleViolation> {
        let active_turn: TurnState = self.require_turn_of(combatant_id)?;

        match action_cost {
            ActionCost::Action => {
                if active_turn.has_used_action() {
                    return Err(RuleViolation::ActionAlreadyUsed { combatant_id });
                }
            }
            ActionCost::BonusAction => {
                if !self.combatants_by_id[&combatant_id].can_take_as_bonus_action(basic_action) {
                    return Err(RuleViolation::NotABonusAction {
                        combatant_id,
                        basic_action,
                    });
                }
                if active_turn.has_used_bonus_action() {
                    return Err(RuleViolation::BonusActionAlreadyUsed { combatant_id });
                }
            }
        }

        Ok(active_turn)
    }

    fn require_reaction_offer(
        &self,
        combatant_id: CombatantID,
    ) -> Result<&InterruptedMove, RuleViolation> {
        self.require_battle_in_progress()?;
        self.require_combatant(combatant_id)?;

        match &self.interrupted_move {
            Some(interrupted_move) if interrupted_move.offer_to(combatant_id).is_some() => {
                Ok(interrupted_move)
            }
            _ => Err(RuleViolation::NoReactionOffered { combatant_id }),
        }
    }

    fn require_combatant(&self, combatant_id: CombatantID) -> Result<&Combatant, RuleViolation> {
        match self.combatants_by_id.get(&combatant_id) {
            Some(combatant) => Ok(combatant),
            None => Err(RuleViolation::UnknownCombatant { combatant_id }),
        }
    }

    fn require_attack(
        &self,
        combatant_id: CombatantID,
        attack_index: usize,
    ) -> Result<AttackDefinition, RuleViolation> {
        let combatant: &Combatant = self.require_combatant(combatant_id)?;
        match combatant.attack(attack_index) {
            Some(attack) => Ok(attack.clone()),
            None => Err(RuleViolation::UnknownAttack {
                combatant_id,
                attack_index,
            }),
        }
    }

    fn check_space_is_free(
        &self,
        position: Position,
        moving_combatant_id: Option<CombatantID>,
    ) -> Result<(), RuleViolation> {
        self.battlefield.check_position(position)?;

        for combatant in self.combatants_by_id.values() {
            if Some(combatant.id()) == moving_combatant_id {
                continue;
            }

            if combatant.occupies_space_at(position, self.battlefield.as_ref()) {
                return Err(RuleViolation::SpaceIsOccupied {
                    position,
                    occupant_id: combatant.id(),
                });
            }
        }

        Ok(())
    }

    fn distance_between(&self, combatant_id: CombatantID, other_combatant_id: CombatantID) -> u32 {
        self.battlefield.distance_in_feet(
            self.combatants_by_id[&combatant_id].position(),
            self.combatants_by_id[&other_combatant_id].position(),
        )
    }

    fn combatants_other_than(&self, combatant_id: CombatantID) -> Vec<&Combatant> {
        let mut other_combatants: Vec<&Combatant> = Vec::new();
        for combatant in self.combatants_by_id.values() {
            if combatant.id() != combatant_id {
                other_combatants.push(combatant);
            }
        }
        other_combatants
    }

    fn is_move_interrupted(&self, combatant_id: CombatantID) -> bool {
        match &self.interrupted_move {
            Some(interrupted_move) => interrupted_move.combatant_id() == combatant_id,
            None => false,
        }
    }

    fn has_conscious_enemy_within(&self, combatant_id: CombatantID, distance_in_feet: u32) -> bool {
        let combatant: &Combatant = &self.combatants_by_id[&combatant_id];
        for other_combatant in self.combatants_by_id.values() {
            let is_conscious_enemy: bool =
                other_combatant.side_id() != combatant.side_id() && other_combatant.is_conscious();
            if is_conscious_enemy
                && self
                    .battlefield
                    .distance_in_feet(combatant.position(), other_combatant.position())
                    <= distance_in_feet
            {
                return true;
            }
        }
        false
    }

    fn find_active_turn(&self, combatant_id: CombatantID) -> Option<TurnState> {
        for active_turn in &self.active_turns {
            if active_turn.combatant_id() == combatant_id {
                return Some(*active_turn);
            }
        }
        None
    }

    fn find_active_turn_mut(&mut self, combatant_id: CombatantID) -> Option<&mut TurnState> {
        self.active_turns
            .iter_mut()
            .find(|active_turn: &&mut TurnState| active_turn.combatant_id() == combatant_id)
    }

    fn is_conscious(&self, combatant_id: CombatantID) -> bool {
        match self.combatants_by_id.get(&combatant_id) {
            Some(combatant) => combatant.is_conscious(),
            None => false,
        }
    }

    fn combatant_ids(&self) -> Vec<CombatantID> {
        let mut combatant_ids: Vec<CombatantID> = Vec::new();
        for combatant_id in self.combatants_by_id.keys() {
            combatant_ids.push(*combatant_id);
        }
        combatant_ids
    }

    fn sides_with_conscious_combatants(&self) -> BTreeSet<SideID> {
        let mut sides_with_conscious_combatants: BTreeSet<SideID> = BTreeSet::new();
        for combatant in self.combatants_by_id.values() {
            if combatant.is_conscious() {
                sides_with_conscious_combatants.insert(combatant.side_id());
            }
        }
        sides_with_conscious_combatants
    }

    fn events_since(&self, first_event_index: usize) -> Vec<BattleEvent> {
        self.event_log[first_event_index..].to_vec()
    }

    fn record(&mut self, event: BattleEvent) {
        self.apply(&event);
        self.event_log.push(event);
    }

    fn apply(&mut self, event: &BattleEvent) {
        match event {
            BattleEvent::CombatantJoined {
                combatant_id,
                side_id,
                stat_block,
                position,
            } => {
                let combatant: Combatant =
                    Combatant::new(*combatant_id, *side_id, stat_block.clone(), *position);
                self.combatants_by_id.insert(*combatant_id, combatant);
                self.next_combatant_id = combatant_id.value() + 1;
            }
            BattleEvent::CombatantPlaced {
                combatant_id,
                position,
            } => {
                if let Some(combatant) = self.combatants_by_id.get_mut(combatant_id) {
                    combatant.set_position(*position);
                }
            }
            BattleEvent::InitiativeRolled {
                combatant_id,
                initiative_total,
                ..
            } => {
                self.initiative_totals_by_combatant_id
                    .insert(*combatant_id, *initiative_total);
            }
            BattleEvent::TurnOrderSet {
                turn_order,
                current_slot_index,
            } => {
                self.turn_order = turn_order.clone();
                self.current_slot_index = *current_slot_index;
            }
            BattleEvent::RoundStarted { round } => {
                self.round = *round;
                self.phase = BattlePhase::InProgress;
                self.combatants_with_a_turn_this_round.clear();
            }
            BattleEvent::TurnSlotStarted { slot_index, .. } => {
                self.current_slot_index = *slot_index;
            }
            BattleEvent::TurnStarted {
                combatant_id,
                movement_in_feet,
            } => {
                self.active_turns
                    .push(TurnState::new(*combatant_id, *movement_in_feet));
                self.combatants_with_a_turn_this_round.insert(*combatant_id);
            }
            BattleEvent::ActionUsed { combatant_id } => {
                if let Some(active_turn) = self.find_active_turn_mut(*combatant_id) {
                    active_turn.mark_action_used();
                }
            }
            BattleEvent::BonusActionUsed { combatant_id } => {
                if let Some(active_turn) = self.find_active_turn_mut(*combatant_id) {
                    active_turn.mark_bonus_action_used();
                }
            }
            BattleEvent::ReactionUsed { combatant_id } => {
                if let Some(combatant) = self.combatants_by_id.get_mut(combatant_id) {
                    combatant.set_has_used_reaction(true);
                }
                if let Some(interrupted_move) = &mut self.interrupted_move {
                    interrupted_move.remove_offer_to(*combatant_id);
                }
            }
            BattleEvent::ReactionDeclined { combatant_id }
            | BattleEvent::ReactionOfferWithdrawn { combatant_id } => {
                if let Some(interrupted_move) = &mut self.interrupted_move {
                    interrupted_move.remove_offer_to(*combatant_id);
                }
            }
            BattleEvent::ReactionRegained { combatant_id } => {
                if let Some(combatant) = self.combatants_by_id.get_mut(combatant_id) {
                    combatant.set_has_used_reaction(false);
                }
            }
            BattleEvent::CombatantMoved {
                combatant_id,
                destination,
                remaining_movement_in_feet,
                ..
            } => {
                if let Some(combatant) = self.combatants_by_id.get_mut(combatant_id) {
                    combatant.set_position(*destination);
                }
                if let Some(active_turn) = self.find_active_turn_mut(*combatant_id) {
                    active_turn.set_remaining_movement(*remaining_movement_in_feet);
                }
            }
            BattleEvent::MoveInterrupted {
                combatant_id,
                remaining_steps,
                offers,
            } => {
                self.interrupted_move = Some(InterruptedMove::new(
                    *combatant_id,
                    remaining_steps.clone(),
                    offers.clone(),
                ));
            }
            BattleEvent::MoveResumed { .. } | BattleEvent::MoveStopped { .. } => {
                self.interrupted_move = None;
            }
            BattleEvent::Disengaged { combatant_id } => {
                if let Some(active_turn) = self.find_active_turn_mut(*combatant_id) {
                    active_turn.mark_disengaged();
                }
            }
            BattleEvent::Dashed {
                combatant_id,
                remaining_movement_in_feet,
                ..
            } => {
                if let Some(active_turn) = self.find_active_turn_mut(*combatant_id) {
                    active_turn.set_remaining_movement(*remaining_movement_in_feet);
                }
            }
            BattleEvent::AttackRolled { .. } => {}
            BattleEvent::DamageDealt {
                target_id,
                remaining_hit_points,
                ..
            } => {
                if let Some(target) = self.combatants_by_id.get_mut(target_id) {
                    target.set_current_hit_points(*remaining_hit_points);
                }
            }
            BattleEvent::HitPointsRestored {
                combatant_id,
                remaining_hit_points,
                ..
            } => {
                if let Some(combatant) = self.combatants_by_id.get_mut(combatant_id) {
                    combatant.set_current_hit_points(*remaining_hit_points);
                }
            }
            BattleEvent::DeathSavingThrowRolled { .. } => {}
            BattleEvent::LifeStateChanged {
                combatant_id,
                life_state,
            } => {
                if let Some(combatant) = self.combatants_by_id.get_mut(combatant_id) {
                    combatant.set_life_state(*life_state);
                }
            }
            BattleEvent::AttackBonusChanged {
                combatant_id,
                attack_index,
                attack_bonus,
            } => {
                if let Some(combatant) = self.combatants_by_id.get_mut(combatant_id) {
                    combatant.set_attack_bonus(*attack_index, *attack_bonus);
                }
            }
            BattleEvent::TurnEnded { combatant_id } => {
                self.active_turns
                    .retain(|active_turn: &TurnState| active_turn.combatant_id() != *combatant_id);
            }
            BattleEvent::BattleEnded { winning_side_id } => {
                self.phase = BattlePhase::Ended {
                    winning_side_id: *winning_side_id,
                };
                self.active_turns.clear();
                self.interrupted_move = None;
            }
        }
    }
}
