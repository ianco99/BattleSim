use rules::battlefields::Position;
use rules::combat::{Battle, RuleViolation};
use rules::combatants::Combatant;

#[derive(Clone, Copy)]
pub(crate) struct Surroundings<'battle> {
    pub battle: &'battle Battle,
    pub combatant: &'battle Combatant,
}

impl<'battle> Surroundings<'battle> {
    pub const SPOT_SPACING_IN_FEET: u32 = 5;

    pub fn is_enemy(&self, other_combatant: &Combatant) -> bool {
        other_combatant.side_id() != self.combatant.side_id()
    }

    pub fn standing_enemies(&self) -> Vec<&'battle Combatant> {
        let mut standing_enemies: Vec<&Combatant> = Vec::new();
        for other_combatant in self.battle.combatants() {
            if self.is_enemy(other_combatant) && !other_combatant.is_down() {
                standing_enemies.push(other_combatant);
            }
        }
        standing_enemies
    }

    pub fn allies(&self) -> Vec<&'battle Combatant> {
        let mut allies: Vec<&Combatant> = Vec::new();
        for other_combatant in self.battle.combatants() {
            if !self.is_enemy(other_combatant) && !other_combatant.has_left() {
                allies.push(other_combatant);
            }
        }
        allies
    }

    pub fn distance_to(&self, other_combatant: &Combatant) -> u32 {
        self.battle
            .battlefield()
            .distance_between_spaces(self.combatant.space(), other_combatant.space())
    }

    pub fn is_next_to(&self, other_combatant: &Combatant) -> bool {
        self.distance_to(other_combatant) <= Surroundings::SPOT_SPACING_IN_FEET
    }

    pub fn nearest_enemy(&self) -> Option<&'battle Combatant> {
        let mut nearest_enemy: Option<&Combatant> = None;
        let mut nearest_distance_in_feet: u32 = u32::MAX;
        for enemy in self.standing_enemies() {
            let distance_in_feet: u32 = self.distance_to(enemy);
            if distance_in_feet < nearest_distance_in_feet {
                nearest_enemy = Some(enemy);
                nearest_distance_in_feet = distance_in_feet;
            }
        }
        nearest_enemy
    }

    pub fn distance_to_nearest_enemy_from(&self, position: Position) -> u32 {
        let mut nearest_distance_in_feet: u32 = u32::MAX;
        for enemy in self.standing_enemies() {
            let distance_in_feet: u32 = self
                .battle
                .battlefield()
                .distance_between_spaces(self.combatant.space_at(position), enemy.space());
            nearest_distance_in_feet = nearest_distance_in_feet.min(distance_in_feet);
        }
        nearest_distance_in_feet
    }

    pub fn cheapest_spot_next_to(&self, target: &Combatant) -> Option<Position> {
        let mut cheapest_spot: Option<Position> = None;
        let mut cheapest_cost_in_feet: u32 = u32::MAX;
        for spot in self.spots_next_to(target) {
            if let Ok(planned_move) = self.battle.plan_move(self.combatant.id(), &[spot])
                && planned_move.movement_cost_in_feet() < cheapest_cost_in_feet
            {
                cheapest_spot = Some(spot);
                cheapest_cost_in_feet = planned_move.movement_cost_in_feet();
            }
        }
        cheapest_spot
    }

    pub fn furthest_step_toward(&self, target: &Combatant) -> Option<Position> {
        let mut furthest_step: Option<Position> = None;
        let mut shortest_distance_in_feet: u32 = self.distance_to(target);
        for step in self
            .battle
            .battlefield()
            .steps_between(self.combatant.position(), target.position())
        {
            let distance_in_feet: u32 = self
                .battle
                .battlefield()
                .distance_between_spaces(self.combatant.space_at(step), target.space());
            match self.battle.plan_move(self.combatant.id(), &[step]) {
                Ok(_) if distance_in_feet < shortest_distance_in_feet => {
                    furthest_step = Some(step);
                    shortest_distance_in_feet = distance_in_feet;
                }
                Err(RuleViolation::NotEnoughMovement { .. }) => break,
                _ => continue,
            }
        }
        furthest_step
    }

    pub fn closest_aggressive_spot(&self, target: &Combatant) -> Option<Position> {
        let mut spots: Vec<Position> = self.spots_next_to(target);
        spots.extend(
            self.battle
                .battlefield()
                .steps_between(self.combatant.position(), target.position()),
        );

        let mut closest_spot: Option<Position> = None;
        let mut shortest_distance_in_feet: u32 = u32::MAX;
        for spot in spots {
            let distance_in_feet: u32 = self
                .battle
                .battlefield()
                .distance_between_spaces(self.combatant.space_at(spot), target.space());
            if distance_in_feet < shortest_distance_in_feet
                && self
                    .battle
                    .plan_aggressive_move(self.combatant.id(), target.id(), &[spot])
                    .is_ok()
            {
                closest_spot = Some(spot);
                shortest_distance_in_feet = distance_in_feet;
            }
        }
        closest_spot
    }

    pub fn safest_spot(&self) -> Option<Position> {
        let start: Position = self.combatant.position();
        let speed_in_feet: u32 = self.combatant.speed_in_feet(self.battle.ruleset());
        let spots_per_direction: u32 = speed_in_feet / Surroundings::SPOT_SPACING_IN_FEET;
        let leftmost_in_feet: u32 = start.x_in_feet.saturating_sub(speed_in_feet);
        let topmost_in_feet: u32 = start.y_in_feet.saturating_sub(speed_in_feet);

        let mut safest_spot: Option<Position> = None;
        let mut greatest_distance_in_feet: u32 = self.distance_to_nearest_enemy_from(start);
        for column in 0..=spots_per_direction * 2 {
            for row in 0..=spots_per_direction * 2 {
                let spot: Position = Position::new(
                    leftmost_in_feet + column * Surroundings::SPOT_SPACING_IN_FEET,
                    topmost_in_feet + row * Surroundings::SPOT_SPACING_IN_FEET,
                );
                let distance_in_feet: u32 = self.distance_to_nearest_enemy_from(spot);
                if distance_in_feet > greatest_distance_in_feet
                    && self.battle.plan_move(self.combatant.id(), &[spot]).is_ok()
                {
                    safest_spot = Some(spot);
                    greatest_distance_in_feet = distance_in_feet;
                }
            }
        }
        safest_spot
    }

    fn spots_next_to(&self, target: &Combatant) -> Vec<Position> {
        self.battle
            .battlefield()
            .positions_next_to(target.space(), self.combatant.space().side_in_feet())
    }
}
