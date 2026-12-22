use crate::battlefields::Position;
use crate::combat::{
    Battle, BattleEvent, InterruptedMove, MoveStep, MovementSource, OpportunityAttackOffer,
    PlannedMove, RuleViolation, TurnState,
};
use crate::combatants::{Combatant, CombatantID};
use crate::conditions::{Condition, ConditionDuration};
use crate::rulesets::Ruleset;

impl Battle {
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

        let other_combatants: Vec<&Combatant> =
            self.state.roster().combatants_other_than(combatant_id);

        let planned_move: PlannedMove = PlannedMove::through(
            mover,
            waypoints,
            &other_combatants,
            self.state.battlefield(),
            self.state.ruleset(),
        )?;
        self.state.check_space_is_free(
            mover.space_at(planned_move.destination()),
            Some(combatant_id),
        )?;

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
        let mut position: Position = self.state.roster()[combatant_id].position();
        for (step_index, step) in steps.iter().enumerate() {
            if step_index >= answered_step_count {
                let offers: Vec<OpportunityAttackOffer> =
                    self.opportunity_attack_offers(combatant_id, position, step.position());
                if !offers.is_empty() {
                    self.record_walked_steps(combatant_id, &steps[..step_index], movement_source);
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
        }

        self.record_walked_steps(combatant_id, steps, movement_source);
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

        self.record(BattleEvent::CombatantMoved {
            combatant_id,
            path,
            destination: last_step.position(),
            movement_cost_in_feet,
            remaining_movement_in_feet,
        });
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
        let other_combatants: Vec<&Combatant> =
            self.state.roster().combatants_other_than(combatant_id);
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
                .state
                .check_space_is_free(mover.space_at(last_step.position()), Some(combatant_id))
                .is_ok(),
            None => true,
        }
    }
}
