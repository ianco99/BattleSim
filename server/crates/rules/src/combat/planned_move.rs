use crate::battlefields::{Battlefield, Position};
use crate::combat::RuleViolation;
use crate::combatants::Combatant;
use crate::ruleset::Ruleset;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedMove {
    path: Vec<Position>,
    destination: Position,
    movement_cost_in_feet: u32,
}

impl PlannedMove {
    pub(crate) fn through(
        mover: &Combatant,
        waypoints: &[Position],
        other_combatants: &[&Combatant],
        battlefield: &dyn Battlefield,
        ruleset: Ruleset,
    ) -> Result<PlannedMove, RuleViolation> {
        let mut path: Vec<Position> = Vec::new();
        let mut movement_cost_in_feet: u32 = 0;
        let mut leg_start: Position = mover.position();

        for waypoint in waypoints {
            battlefield.check_position(*waypoint)?;
            movement_cost_in_feet = movement_cost_in_feet
                .saturating_add(battlefield.distance_in_feet(leg_start, *waypoint));

            let mut step_start: Position = leg_start;
            for step in battlefield.steps_between(leg_start, *waypoint) {
                if let Some(occupant) =
                    PlannedMove::occupant_at(step, other_combatants, battlefield)
                {
                    if !mover.can_move_through_space_of(occupant, ruleset) {
                        return Err(RuleViolation::MovementBlocked {
                            blocker_id: occupant.id(),
                            position: step,
                        });
                    }

                    let difficult_terrain_cost_in_feet: u32 =
                        battlefield.distance_in_feet(step_start, step);
                    movement_cost_in_feet =
                        movement_cost_in_feet.saturating_add(difficult_terrain_cost_in_feet);
                }

                path.push(step);
                step_start = step;
            }

            leg_start = *waypoint;
        }

        if path.is_empty() {
            return Err(RuleViolation::PathGoesNowhere {
                combatant_id: mover.id(),
            });
        }

        Ok(PlannedMove {
            path,
            destination: leg_start,
            movement_cost_in_feet,
        })
    }

    pub fn path(&self) -> &[Position] {
        &self.path
    }

    pub fn destination(&self) -> Position {
        self.destination
    }

    pub fn movement_cost_in_feet(&self) -> u32 {
        self.movement_cost_in_feet
    }

    fn occupant_at<'a>(
        position: Position,
        other_combatants: &[&'a Combatant],
        battlefield: &dyn Battlefield,
    ) -> Option<&'a Combatant> {
        for other_combatant in other_combatants {
            if other_combatant.occupies_space_at(position, battlefield) {
                return Some(*other_combatant);
            }
        }
        None
    }
}
