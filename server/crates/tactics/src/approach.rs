use rules::actions::ActionCost;
use rules::combat::{Intent, TurnState};
use rules::combatants::Combatant;

use crate::surroundings::Surroundings;

pub(crate) struct Approach<'battle> {
    surroundings: Surroundings<'battle>,
    turn: &'battle TurnState,
}

impl<'battle> Approach<'battle> {
    pub fn new(surroundings: Surroundings<'battle>, turn: &'battle TurnState) -> Approach<'battle> {
        Approach { surroundings, turn }
    }

    pub fn intents(&self) -> Vec<Intent> {
        let combatant: &Combatant = self.surroundings.combatant;
        let has_acted: bool = self.turn.has_attacked() || !self.turn.spells_cast().is_empty();
        let nearest_enemy: &Combatant = match self.surroundings.nearest_enemy() {
            Some(nearest_enemy) => nearest_enemy,
            None => return Vec::new(),
        };
        if has_acted || self.surroundings.is_next_to(nearest_enemy) {
            return Vec::new();
        }

        let mut intents: Vec<Intent> = Vec::new();
        let closer_spot = self
            .surroundings
            .cheapest_spot_next_to(nearest_enemy)
            .or_else(|| self.surroundings.furthest_step_toward(nearest_enemy));
        if let Some(closer_spot) = closer_spot {
            intents.push(Intent::Move {
                combatant_id: combatant.id(),
                waypoints: vec![closer_spot],
            });
        }
        if let Some(aggressive_spot) = self.surroundings.closest_aggressive_spot(nearest_enemy) {
            intents.push(Intent::MoveAggressively {
                combatant_id: combatant.id(),
                target_id: nearest_enemy.id(),
                waypoints: vec![aggressive_spot],
            });
        }
        if !self.turn.has_used_action()
            && combatant.speed_in_feet(self.surroundings.battle.ruleset()) > 0
        {
            intents.push(Intent::Dash {
                combatant_id: combatant.id(),
                action_cost: ActionCost::Action,
            });
        }
        intents
    }
}
