use crate::areas::ActiveAreas;
use crate::battlefields::{Battlefield, OccupiedSpace, Position};
use crate::combat::{MoveStep, RuleViolation};
use crate::combatants::Combatant;
use crate::conditions::Condition;
use crate::rulesets::Ruleset;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedMove {
    steps: Vec<MoveStep>,
    destination: Position,
    movement_cost_in_feet: u32,
}

impl PlannedMove {
    const COST_PER_FOOT_OF_DIFFICULT_TERRAIN: u32 = 2;

    pub(crate) fn through(
        mover: &Combatant,
        waypoints: &[Position],
        other_combatants: &[&Combatant],
        is_dragging_someone: bool,
        active_areas: &ActiveAreas,
        battlefield: &dyn Battlefield,
        ruleset: &dyn Ruleset,
    ) -> Result<PlannedMove, RuleViolation> {
        let mut steps: Vec<MoveStep> = Vec::new();
        let mut movement_cost_in_feet: u32 = 0;
        let mut leg_start: Position = mover.position();
        let mut previous_position: Position = mover.position();
        let is_crawling: bool = mover.conditions().has(Condition::Prone);

        for waypoint in waypoints {
            battlefield.check_space(mover.space_at(*waypoint))?;

            let mut walked_leg_distance_in_feet: u32 = 0;
            for position in battlefield.steps_between(leg_start, *waypoint) {
                let leg_distance_in_feet: u32 = battlefield.distance_in_feet(leg_start, position);
                let step_distance_in_feet: u32 =
                    leg_distance_in_feet.saturating_sub(walked_leg_distance_in_feet);

                PlannedMove::check_step(
                    previous_position,
                    position,
                    mover,
                    other_combatants,
                    battlefield,
                    ruleset,
                )?;

                let mut movement_cost_per_foot: u32 =
                    active_areas.movement_cost_per_foot_at(position, mover, battlefield);
                if PlannedMove::is_difficult_terrain(
                    position,
                    mover,
                    other_combatants,
                    battlefield,
                    ruleset,
                ) {
                    movement_cost_per_foot =
                        movement_cost_per_foot.max(PlannedMove::COST_PER_FOOT_OF_DIFFICULT_TERRAIN);
                }
                if is_crawling {
                    movement_cost_per_foot += 1;
                }
                if is_dragging_someone {
                    movement_cost_per_foot += 1;
                }
                let step_cost_in_feet: u32 =
                    step_distance_in_feet.saturating_mul(movement_cost_per_foot);

                steps.push(MoveStep::new(position, step_cost_in_feet));
                movement_cost_in_feet = movement_cost_in_feet.saturating_add(step_cost_in_feet);
                walked_leg_distance_in_feet = leg_distance_in_feet;
                previous_position = position;
            }

            leg_start = *waypoint;
        }

        if steps.is_empty() {
            return Err(RuleViolation::PathGoesNowhere {
                combatant_id: mover.id(),
            });
        }

        Ok(PlannedMove {
            steps,
            destination: leg_start,
            movement_cost_in_feet,
        })
    }

    pub fn steps(&self) -> &[MoveStep] {
        &self.steps
    }

    pub fn destination(&self) -> Position {
        self.destination
    }

    pub fn movement_cost_in_feet(&self) -> u32 {
        self.movement_cost_in_feet
    }

    pub(crate) fn is_approaching(
        &self,
        start: OccupiedSpace,
        target_space: OccupiedSpace,
        battlefield: &dyn Battlefield,
    ) -> bool {
        let start_distance_in_feet: u32 = battlefield.distance_between_spaces(start, target_space);
        let mut previous_distance_in_feet: u32 = start_distance_in_feet;
        for step in &self.steps {
            let distance_in_feet: u32 =
                battlefield.distance_between_spaces(start.moved_to(step.position()), target_space);
            if distance_in_feet > previous_distance_in_feet {
                return false;
            }
            previous_distance_in_feet = distance_in_feet;
        }
        previous_distance_in_feet < start_distance_in_feet
    }

    pub(crate) fn check_step(
        from: Position,
        to: Position,
        mover: &Combatant,
        other_combatants: &[&Combatant],
        battlefield: &dyn Battlefield,
        ruleset: &dyn Ruleset,
    ) -> Result<(), RuleViolation> {
        let space_after_step: OccupiedSpace = mover.space_at(to);
        for other_combatant in other_combatants {
            if other_combatant.occupies_part_of(space_after_step, battlefield)
                && !mover.can_move_through_space_of(other_combatant, ruleset)
            {
                return Err(RuleViolation::MovementBlocked {
                    blocker_id: other_combatant.id(),
                    position: to,
                });
            }

            let is_feared: bool = mover.conditions().has(Condition::Frightened {
                source_id: other_combatant.id(),
            });
            if is_feared
                && battlefield.distance_between_spaces(space_after_step, other_combatant.space())
                    < battlefield
                        .distance_between_spaces(mover.space_at(from), other_combatant.space())
            {
                return Err(RuleViolation::TooFrightenedToApproach {
                    combatant_id: mover.id(),
                    source_id: other_combatant.id(),
                });
            }
        }
        Ok(())
    }

    fn is_difficult_terrain(
        position: Position,
        mover: &Combatant,
        other_combatants: &[&Combatant],
        battlefield: &dyn Battlefield,
        ruleset: &dyn Ruleset,
    ) -> bool {
        for other_combatant in other_combatants {
            if other_combatant.occupies_part_of(mover.space_at(position), battlefield)
                && mover.is_slowed_by_space_of(other_combatant, ruleset)
            {
                return true;
            }
        }
        false
    }
}
