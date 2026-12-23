use crate::battlefields::Position;
use crate::combat::{
    Battle, BattleEvent, InterruptedMove, MoveStep, MovementSource, OpportunityAttackOffer,
    PlannedMove, RuleViolation, TurnState,
};
use crate::combatants::{Combatant, CombatantID, CreatureSize};
use crate::conditions::{Condition, ConditionDuration};
use crate::rulesets::Ruleset;

impl Battle {
    const SIZE_STEPS_TO_CARRY_WITH_EASE: u32 = 2;

    pub fn plan_move(
        &self,
        combatant_id: CombatantID,
        waypoints: &[Position],
    ) -> Result<PlannedMove, RuleViolation> {
        let active_turn: &TurnState = self.state.require_turn_of(combatant_id)?;
        self.plan_walk(
            combatant_id,
            waypoints,
            active_turn.remaining_movement_in_feet(),
        )
    }

    pub(super) fn plan_walk(
        &self,
        combatant_id: CombatantID,
        waypoints: &[Position],
        available_movement_in_feet: u32,
    ) -> Result<PlannedMove, RuleViolation> {
        let mover: &Combatant = &self.state.roster()[combatant_id];
        if !mover.can_move(self.state.ruleset()) {
            return Err(RuleViolation::CannotMove { combatant_id });
        }

        let planned_move: PlannedMove = PlannedMove::through(
            mover,
            waypoints,
            &self.combatants_in_the_way_of(combatant_id),
            self.is_dragging_a_burden(combatant_id),
            self.state.active_areas(),
            self.state.battlefield(),
            self.state.ruleset(),
        )?;
        self.check_destination(combatant_id, planned_move.destination())?;

        if planned_move.movement_cost_in_feet() > available_movement_in_feet {
            return Err(RuleViolation::NotEnoughMovement {
                combatant_id,
                movement_cost_in_feet: planned_move.movement_cost_in_feet(),
                remaining_movement_in_feet: available_movement_in_feet,
            });
        }

        Ok(planned_move)
    }

    pub(super) fn resolve_move(
        &mut self,
        combatant_id: CombatantID,
        waypoints: &[Position],
    ) -> Result<(), RuleViolation> {
        let planned_move: PlannedMove = self.plan_move(combatant_id, waypoints)?;
        self.walk(combatant_id, planned_move.steps(), 0, MovementSource::Turn);
        Ok(())
    }

    pub(super) fn resolve_drop_prone(
        &mut self,
        combatant_id: CombatantID,
    ) -> Result<(), RuleViolation> {
        self.state.require_turn_of(combatant_id)?;
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        if combatant.conditions().has(Condition::Prone) {
            return Err(RuleViolation::AlreadyHasCondition {
                combatant_id,
                condition: Condition::Prone,
            });
        }
        let ruleset: &dyn Ruleset = self.state.ruleset();
        if !ruleset.can_drop_prone_without_speed() && !combatant.can_move(ruleset) {
            return Err(RuleViolation::CannotMove { combatant_id });
        }

        self.apply_condition(
            combatant_id,
            Condition::Prone,
            &ConditionDuration::UntilRemoved,
            combatant_id,
        );
        Ok(())
    }

    pub(super) fn resolve_stand_up(
        &mut self,
        combatant_id: CombatantID,
    ) -> Result<(), RuleViolation> {
        let active_turn: &TurnState = self.state.require_turn_of(combatant_id)?;
        let ruleset: &dyn Ruleset = self.state.ruleset();
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        if !combatant.conditions().has(Condition::Prone) {
            return Err(RuleViolation::DoesNotHaveCondition {
                combatant_id,
                condition: Condition::Prone,
            });
        }
        if !combatant.can_move(ruleset) {
            return Err(RuleViolation::CannotMove { combatant_id });
        }

        let movement_cost_in_feet: u32 = combatant.speed_in_feet(ruleset) / 2;
        let remaining_movement_in_feet: u32 = active_turn.remaining_movement_in_feet();
        if movement_cost_in_feet > remaining_movement_in_feet {
            return Err(RuleViolation::NotEnoughMovement {
                combatant_id,
                movement_cost_in_feet,
                remaining_movement_in_feet,
            });
        }

        self.record(BattleEvent::StoodUp {
            combatant_id,
            movement_cost_in_feet,
            remaining_movement_in_feet: remaining_movement_in_feet - movement_cost_in_feet,
        });
        Ok(())
    }

    pub(super) fn walk(
        &mut self,
        combatant_id: CombatantID,
        steps: &[MoveStep],
        answered_step_count: usize,
        movement_source: MovementSource,
    ) {
        self.walk_steps(combatant_id, steps, answered_step_count, movement_source);
        if !self.state.active_areas().is_empty() {
            self.settle_consequences();
        }
    }

    fn walk_steps(
        &mut self,
        combatant_id: CombatantID,
        steps: &[MoveStep],
        answered_step_count: usize,
        movement_source: MovementSource,
    ) {
        let mut position: Position = self.state.roster()[combatant_id].position();
        let mut recorded_step_count: usize = 0;
        for (step_index, step) in steps.iter().enumerate() {
            if step_index >= answered_step_count {
                let offers: Vec<OpportunityAttackOffer> =
                    self.opportunity_attack_offers(combatant_id, position, step.position());
                if !offers.is_empty() {
                    self.record_walked_steps(
                        combatant_id,
                        &steps[recorded_step_count..step_index],
                        movement_source,
                    );
                    self.record(BattleEvent::MoveInterrupted {
                        combatant_id,
                        movement_source,
                        remaining_steps: steps[step_index..].to_vec(),
                        offers,
                    });
                    return;
                }
            }

            position = step.position();
            if self.is_step_noticed_by_an_area(combatant_id, position) {
                self.record_walked_steps(
                    combatant_id,
                    &steps[recorded_step_count..=step_index],
                    movement_source,
                );
                recorded_step_count = step_index + 1;
                if !self.can_walk_on_after_areas_act(combatant_id) {
                    if recorded_step_count < steps.len() {
                        self.record(BattleEvent::MoveStopped { combatant_id });
                    }
                    return;
                }
            }
        }

        self.record_walked_steps(combatant_id, &steps[recorded_step_count..], movement_source);
    }

    fn check_destination(
        &self,
        combatant_id: CombatantID,
        destination: Position,
    ) -> Result<(), RuleViolation> {
        let mut moving_combatant_ids: Vec<CombatantID> = self.combatant_ids_held_by(combatant_id);
        moving_combatant_ids.push(combatant_id);
        self.state.check_space_is_free_apart_from(
            self.state.roster()[combatant_id].space_at(destination),
            &moving_combatant_ids,
        )
    }

    fn combatant_ids_held_by(&self, grappler_id: CombatantID) -> Vec<CombatantID> {
        let mut held_combatant_ids: Vec<CombatantID> = Vec::new();
        for combatant in self.state.roster().combatants_other_than(grappler_id) {
            if combatant
                .conditions()
                .has(Condition::Grappled { grappler_id })
            {
                held_combatant_ids.push(combatant.id());
            }
        }
        held_combatant_ids
    }

    fn combatants_in_the_way_of(&self, combatant_id: CombatantID) -> Vec<&Combatant> {
        let held_combatant_ids: Vec<CombatantID> = self.combatant_ids_held_by(combatant_id);
        let mut combatants_in_the_way: Vec<&Combatant> = Vec::new();
        for other_combatant in self.state.roster().combatants_other_than(combatant_id) {
            if !held_combatant_ids.contains(&other_combatant.id()) {
                combatants_in_the_way.push(other_combatant);
            }
        }
        combatants_in_the_way
    }

    fn is_dragging_a_burden(&self, combatant_id: CombatantID) -> bool {
        let size: CreatureSize = self.state.roster()[combatant_id].stat_block().size;
        for held_combatant_id in self.combatant_ids_held_by(combatant_id) {
            let held_size: CreatureSize = self.state.roster()[held_combatant_id].stat_block().size;
            if held_size >= size
                || held_size.steps_apart(size) < Battle::SIZE_STEPS_TO_CARRY_WITH_EASE
            {
                return true;
            }
        }
        false
    }

    fn drag_held_combatants(&mut self, grappler_id: CombatantID, start: Position) {
        for held_combatant_id in self.combatant_ids_held_by(grappler_id) {
            if let Some(destination) = self.dragged_position(grappler_id, held_combatant_id, start)
            {
                self.record(BattleEvent::CombatantDragged {
                    combatant_id: held_combatant_id,
                    destination,
                });
            }
        }
    }

    fn dragged_position(
        &self,
        grappler_id: CombatantID,
        held_combatant_id: CombatantID,
        start: Position,
    ) -> Option<Position> {
        let grappler: &Combatant = &self.state.roster()[grappler_id];
        let held_combatant: &Combatant = &self.state.roster()[held_combatant_id];
        if let Some(position) = held_combatant
            .position()
            .moved_along(start, grappler.position())
            && self
                .state
                .check_space_is_free(held_combatant.space_at(position), Some(held_combatant_id))
                .is_ok()
        {
            return Some(position);
        }

        let mut nearest_position: Option<Position> = None;
        let mut shortest_distance_in_feet: u32 = u32::MAX;
        for position in self
            .state
            .battlefield()
            .positions_next_to(grappler.space(), held_combatant.space().side_in_feet())
        {
            let distance_in_feet: u32 = self
                .state
                .battlefield()
                .distance_in_feet(held_combatant.position(), position);
            if distance_in_feet < shortest_distance_in_feet
                && self
                    .state
                    .check_space_is_free(held_combatant.space_at(position), Some(held_combatant_id))
                    .is_ok()
            {
                nearest_position = Some(position);
                shortest_distance_in_feet = distance_in_feet;
            }
        }
        nearest_position
    }

    fn record_walked_steps(
        &mut self,
        combatant_id: CombatantID,
        steps: &[MoveStep],
        movement_source: MovementSource,
    ) {
        let last_step: MoveStep = match steps.last() {
            Some(last_step) => *last_step,
            None => return,
        };
        let mut remaining_movement_in_feet: u32 =
            match self.state.turn_tracker().find_active_turn(combatant_id) {
                Some(active_turn) => active_turn.remaining_movement_in_feet(),
                None => 0,
            };

        let mut path: Vec<Position> = Vec::new();
        let mut movement_cost_in_feet: u32 = 0;
        for step in steps {
            path.push(step.position());
            movement_cost_in_feet =
                movement_cost_in_feet.saturating_add(step.movement_cost_in_feet());
        }
        if movement_source == MovementSource::Turn {
            remaining_movement_in_feet =
                remaining_movement_in_feet.saturating_sub(movement_cost_in_feet);
        }

        let start: Position = self.state.roster()[combatant_id].position();
        self.record(BattleEvent::CombatantMoved {
            combatant_id,
            path,
            destination: last_step.position(),
            movement_cost_in_feet,
            remaining_movement_in_feet,
        });
        self.drag_held_combatants(combatant_id, start);
    }

    pub(super) fn settle_interrupted_move(&mut self) {
        if self.state.interrupted_action().is_some() {
            return;
        }
        let interrupted_move: InterruptedMove = match self.state.interrupted_move() {
            Some(interrupted_move) => interrupted_move.clone(),
            None => return,
        };
        let combatant_id: CombatantID = interrupted_move.combatant_id();

        if !self.state.roster()[combatant_id].can_move(self.state.ruleset()) {
            self.record(BattleEvent::MoveStopped { combatant_id });
            return;
        }

        let position: Position = self.state.roster()[combatant_id].position();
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
        self.walk(
            combatant_id,
            interrupted_move.remaining_steps(),
            1,
            interrupted_move.movement_source(),
        );
    }

    fn is_path_clear(&self, combatant_id: CombatantID, steps: &[MoveStep]) -> bool {
        let mover: &Combatant = &self.state.roster()[combatant_id];
        let other_combatants: Vec<&Combatant> = self.combatants_in_the_way_of(combatant_id);
        let mut previous_position: Position = mover.position();
        for step in steps {
            let is_passable: bool = PlannedMove::check_step(
                previous_position,
                step.position(),
                mover,
                &other_combatants,
                self.state.battlefield(),
                self.state.ruleset(),
            )
            .is_ok();
            if !is_passable {
                return false;
            }
            previous_position = step.position();
        }

        match steps.last() {
            Some(last_step) => self
                .check_destination(combatant_id, last_step.position())
                .is_ok(),
            None => true,
        }
    }
}
