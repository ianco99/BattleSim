use rules::attacks::AttackRange;
use rules::battlefields::Position;
use rules::combat::{Battle, BattlePhase, Intent, RuleViolation, TurnState};
use rules::combatants::{Combatant, CombatantID};

use crate::event_printer::EventPrinter;

pub struct SkirmishDirector {
    battle: Battle,
    event_printer: EventPrinter,
}

impl SkirmishDirector {
    const ATTACK_INDEX: usize = 0;
    const SPOT_SPACING_IN_FEET: u32 = 5;

    pub fn new(battle: Battle, event_printer: EventPrinter) -> SkirmishDirector {
        SkirmishDirector {
            battle,
            event_printer,
        }
    }

    pub fn run(mut self) {
        while let Some(active_turn) = self.battle.active_turns().first().copied() {
            self.take_turn(active_turn.combatant_id());
            self.event_printer.print_new_events(&self.battle);
        }

        println!();
        for combatant in self.battle.combatants() {
            println!(
                "{} at {}: {}/{} HP, {}",
                combatant.name(),
                combatant.position(),
                combatant.hit_points().current(),
                combatant.hit_points().maximum(),
                combatant.life_state()
            );
        }
    }

    fn take_turn(&mut self, combatant_id: CombatantID) {
        if let Some(target_id) = self.nearest_conscious_enemy_of(combatant_id) {
            if !self.can_reach(combatant_id, target_id) {
                self.approach(combatant_id, target_id);
            }

            if !self.can_reach(combatant_id, target_id) {
                self.submit(Intent::Dash { combatant_id });
                self.approach(combatant_id, target_id);
            }

            if self.can_reach(combatant_id, target_id) && !self.has_used_action(combatant_id) {
                self.submit(Intent::Attack {
                    attacker_id: combatant_id,
                    target_id,
                    attack_index: SkirmishDirector::ATTACK_INDEX,
                });
            }
        }

        if self.battle.phase() == BattlePhase::InProgress && self.has_turn(combatant_id) {
            self.submit(Intent::EndTurn { combatant_id });
        }
    }

    fn approach(&mut self, combatant_id: CombatantID, target_id: CombatantID) {
        let mut destination: Option<Position> = self.cheapest_spot_next_to(combatant_id, target_id);
        if destination.is_none() {
            destination = self.furthest_step_toward(combatant_id, target_id);
        }

        if let Some(destination) = destination {
            self.submit(Intent::Move {
                combatant_id,
                waypoints: vec![destination],
            });
        }
    }

    fn cheapest_spot_next_to(
        &self,
        combatant_id: CombatantID,
        target_id: CombatantID,
    ) -> Option<Position> {
        let target_position: Position = self.combatant(target_id).position();

        let mut cheapest_spot: Option<Position> = None;
        let mut cheapest_cost_in_feet: u32 = u32::MAX;
        for spot in SkirmishDirector::spots_next_to(target_position) {
            if let Ok(planned_move) = self.battle.plan_move(combatant_id, &[spot])
                && planned_move.movement_cost_in_feet() < cheapest_cost_in_feet
            {
                cheapest_spot = Some(spot);
                cheapest_cost_in_feet = planned_move.movement_cost_in_feet();
            }
        }
        cheapest_spot
    }

    fn furthest_step_toward(
        &self,
        combatant_id: CombatantID,
        target_id: CombatantID,
    ) -> Option<Position> {
        let start: Position = self.combatant(combatant_id).position();
        let target_position: Position = self.combatant(target_id).position();

        let mut furthest_step: Option<Position> = None;
        for step in self
            .battle
            .battlefield()
            .steps_between(start, target_position)
        {
            match self.battle.plan_move(combatant_id, &[step]) {
                Ok(_) => furthest_step = Some(step),
                Err(RuleViolation::NotEnoughMovement { .. }) => break,
                Err(_) => continue,
            }
        }
        furthest_step
    }

    fn spots_next_to(position: Position) -> Vec<Position> {
        let mut columns: Vec<u32> = vec![
            position.x_in_feet,
            position.x_in_feet + SkirmishDirector::SPOT_SPACING_IN_FEET,
        ];
        if let Some(left_column) = position
            .x_in_feet
            .checked_sub(SkirmishDirector::SPOT_SPACING_IN_FEET)
        {
            columns.push(left_column);
        }

        let mut rows: Vec<u32> = vec![
            position.y_in_feet,
            position.y_in_feet + SkirmishDirector::SPOT_SPACING_IN_FEET,
        ];
        if let Some(upper_row) = position
            .y_in_feet
            .checked_sub(SkirmishDirector::SPOT_SPACING_IN_FEET)
        {
            rows.push(upper_row);
        }

        let mut spots: Vec<Position> = Vec::new();
        for column in &columns {
            for row in &rows {
                let spot: Position = Position::new(*column, *row);
                if spot != position {
                    spots.push(spot);
                }
            }
        }
        spots
    }

    fn nearest_conscious_enemy_of(&self, combatant_id: CombatantID) -> Option<CombatantID> {
        let combatant: &Combatant = self.combatant(combatant_id);

        let mut nearest_enemy_id: Option<CombatantID> = None;
        let mut nearest_distance_in_feet: u32 = u32::MAX;
        for other_combatant in self.battle.combatants() {
            if other_combatant.side_id() == combatant.side_id() || !other_combatant.is_conscious() {
                continue;
            }

            let distance_in_feet: u32 = self
                .battle
                .battlefield()
                .distance_in_feet(combatant.position(), other_combatant.position());
            if distance_in_feet < nearest_distance_in_feet {
                nearest_enemy_id = Some(other_combatant.id());
                nearest_distance_in_feet = distance_in_feet;
            }
        }
        nearest_enemy_id
    }

    fn can_reach(&self, combatant_id: CombatantID, target_id: CombatantID) -> bool {
        let distance_in_feet: u32 = self.battle.battlefield().distance_in_feet(
            self.combatant(combatant_id).position(),
            self.combatant(target_id).position(),
        );
        self.attack_range_of(combatant_id)
            .can_reach(distance_in_feet)
    }

    fn attack_range_of(&self, combatant_id: CombatantID) -> AttackRange {
        self.combatant(combatant_id)
            .attack(SkirmishDirector::ATTACK_INDEX)
            .expect("every skirmish combatant has an attack")
            .range
    }

    fn has_used_action(&self, combatant_id: CombatantID) -> bool {
        match self.active_turn_of(combatant_id) {
            Some(active_turn) => active_turn.has_used_action(),
            None => true,
        }
    }

    fn has_turn(&self, combatant_id: CombatantID) -> bool {
        self.active_turn_of(combatant_id).is_some()
    }

    fn active_turn_of(&self, combatant_id: CombatantID) -> Option<TurnState> {
        for active_turn in self.battle.active_turns() {
            if active_turn.combatant_id() == combatant_id {
                return Some(*active_turn);
            }
        }
        None
    }

    fn combatant(&self, combatant_id: CombatantID) -> &Combatant {
        self.battle
            .combatant(combatant_id)
            .expect("the skirmish only uses combatants it added")
    }

    fn submit(&mut self, intent: Intent) {
        self.battle
            .submit(intent)
            .expect("the director only submits intents the rules allow");
    }
}
