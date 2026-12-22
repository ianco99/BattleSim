use crate::battlefields::{Battlefield, Position};
use crate::combat::{MoveStep, RuleViolation};
use crate::combatants::Combatant;
use crate::ruleset::Ruleset;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedMove {
    steps: Vec<MoveStep>,
    destination: Position,
    movement_cost_in_feet: u32,
}

impl PlannedMove {
    const DIFFICULT_TERRAIN_COST_MULTIPLIER: u32 = 2;

    pub(crate) fn through(
        mover: &Combatant,
        waypoints: &[Position],
        other_combatants: &[&Combatant],
        battlefield: &dyn Battlefield,
        ruleset: Ruleset,
    ) -> Result<PlannedMove, RuleViolation> {
        let mut steps: Vec<MoveStep> = Vec::new();
        let mut movement_cost_in_feet: u32 = 0;
        let mut leg_start: Position = mover.position();

        for waypoint in waypoints {
            battlefield.check_position(*waypoint)?;

            let mut walked_leg_distance_in_feet: u32 = 0;
            for position in battlefield.steps_between(leg_start, *waypoint) {
                let leg_distance_in_feet: u32 = battlefield.distance_in_feet(leg_start, position);
                let mut step_cost_in_feet: u32 =
                    leg_distance_in_feet.saturating_sub(walked_leg_distance_in_feet);

                PlannedMove::check_is_passable(
                    position,
                    mover,
                    other_combatants,
                    battlefield,
                    ruleset,
                )?;
                if PlannedMove::is_difficult_terrain(
                    position,
                    mover,
                    other_combatants,
                    battlefield,
                    ruleset,
                ) {
                    step_cost_in_feet = step_cost_in_feet
                        .saturating_mul(PlannedMove::DIFFICULT_TERRAIN_COST_MULTIPLIER);
                }

                steps.push(MoveStep::new(position, step_cost_in_feet));
                movement_cost_in_feet = movement_cost_in_feet.saturating_add(step_cost_in_feet);
                walked_leg_distance_in_feet = leg_distance_in_feet;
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

    pub(crate) fn check_is_passable(
        position: Position,
        mover: &Combatant,
        other_combatants: &[&Combatant],
        battlefield: &dyn Battlefield,
        ruleset: Ruleset,
    ) -> Result<(), RuleViolation> {
        for other_combatant in other_combatants {
            if other_combatant.occupies_space_at(position, battlefield)
                && !mover.can_move_through_space_of(other_combatant, ruleset)
            {
                return Err(RuleViolation::MovementBlocked {
                    blocker_id: other_combatant.id(),
                    position,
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
        ruleset: Ruleset,
    ) -> bool {
        for other_combatant in other_combatants {
            if other_combatant.occupies_space_at(position, battlefield)
                && mover.is_slowed_by_space_of(other_combatant, ruleset)
            {
                return true;
            }
        }
        false
    }
}
