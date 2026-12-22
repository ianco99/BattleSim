use rules::actions::{ActionCost, BasicAction};
use rules::attacks::AttackDefinition;
use rules::battlefields::Position;
use rules::combat::{
    Battle, Intent, InterruptedMove, OpportunityAttackOffer, RuleViolation, TurnState,
};
use rules::combatants::{Combatant, CombatantID};
use rules::conditions::Condition;

use crate::event_printer::EventPrinter;

pub struct SkirmishDirector {
    battle: Battle,
    event_printer: EventPrinter,
}

impl SkirmishDirector {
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
        if self.can_keep_acting(combatant_id) {
            self.stand_up_if_prone(combatant_id);
            self.slip_out_of_melee(combatant_id);
            self.hide_before_shooting(combatant_id);
            self.fight(combatant_id);
        }

        if self.has_turn(combatant_id) {
            self.submit(Intent::EndTurn { combatant_id });
        }
    }

    fn fight(&mut self, combatant_id: CombatantID) {
        let target_id: CombatantID = match self.choose_target_for(combatant_id) {
            Some(target_id) => target_id,
            None => return,
        };

        if self.attack_reaching(combatant_id, target_id).is_none() {
            self.approach(combatant_id, target_id);
        }

        if self.can_keep_acting(combatant_id)
            && self.attack_reaching(combatant_id, target_id).is_none()
        {
            self.submit(Intent::Dash {
                combatant_id,
                action_cost: ActionCost::Action,
            });
            self.approach(combatant_id, target_id);
        }

        if self.can_keep_acting(combatant_id)
            && !self.has_used_action(combatant_id)
            && let Some(attack_index) = self.attack_reaching(combatant_id, target_id)
        {
            self.submit(Intent::Attack {
                attacker_id: combatant_id,
                target_id,
                attack_index,
            });
        }
    }

    fn stand_up_if_prone(&mut self, combatant_id: CombatantID) {
        if self
            .combatant(combatant_id)
            .conditions()
            .has(Condition::Prone)
        {
            self.submit(Intent::StandUp { combatant_id });
        }
    }

    fn hide_before_shooting(&mut self, combatant_id: CombatantID) {
        let combatant: &Combatant = self.combatant(combatant_id);
        let has_bonus_action: bool = match self.active_turn_of(combatant_id) {
            Some(active_turn) => !active_turn.has_used_bonus_action(),
            None => false,
        };
        if has_bonus_action
            && self.has_ranged_attack(combatant_id)
            && combatant.can_take_as_bonus_action(BasicAction::Hide)
            && combatant.hiding_stealth_total().is_none()
        {
            self.submit(Intent::Hide {
                combatant_id,
                action_cost: ActionCost::BonusAction,
            });
        }
    }

    fn slip_out_of_melee(&mut self, combatant_id: CombatantID) {
        let combatant: &Combatant = self.combatant(combatant_id);
        let is_nimble_archer: bool = combatant.can_take_as_bonus_action(BasicAction::Disengage)
            && self.has_ranged_attack(combatant_id);
        let distance_to_nearest_enemy_in_feet: u32 =
            self.distance_to_nearest_enemy_in_feet(combatant_id, combatant.position());
        if !is_nimble_archer
            || distance_to_nearest_enemy_in_feet > SkirmishDirector::SPOT_SPACING_IN_FEET
        {
            return;
        }

        if let Some(destination) = self.safest_spot_for(combatant_id) {
            self.submit(Intent::Disengage {
                combatant_id,
                action_cost: ActionCost::BonusAction,
            });
            self.submit(Intent::Move {
                combatant_id,
                waypoints: vec![destination],
            });
        }
    }

    fn safest_spot_for(&self, combatant_id: CombatantID) -> Option<Position> {
        let combatant: &Combatant = self.combatant(combatant_id);
        let start: Position = combatant.position();
        let speed_in_feet: u32 = combatant.speed_in_feet(self.battle.ruleset());
        let spots_per_direction: u32 = speed_in_feet / SkirmishDirector::SPOT_SPACING_IN_FEET;
        let leftmost_in_feet: u32 = start.x_in_feet.saturating_sub(speed_in_feet);
        let topmost_in_feet: u32 = start.y_in_feet.saturating_sub(speed_in_feet);

        let mut safest_spot: Option<Position> = None;
        let mut greatest_distance_in_feet: u32 =
            self.distance_to_nearest_enemy_in_feet(combatant_id, start);
        for column in 0..=spots_per_direction * 2 {
            for row in 0..=spots_per_direction * 2 {
                let spot: Position = Position::new(
                    leftmost_in_feet + column * SkirmishDirector::SPOT_SPACING_IN_FEET,
                    topmost_in_feet + row * SkirmishDirector::SPOT_SPACING_IN_FEET,
                );
                let distance_in_feet: u32 =
                    self.distance_to_nearest_enemy_in_feet(combatant_id, spot);
                if distance_in_feet > greatest_distance_in_feet
                    && self.battle.plan_move(combatant_id, &[spot]).is_ok()
                {
                    safest_spot = Some(spot);
                    greatest_distance_in_feet = distance_in_feet;
                }
            }
        }
        safest_spot
    }

    fn choose_target_for(&self, combatant_id: CombatantID) -> Option<CombatantID> {
        let mut weakest_enemy_id: Option<CombatantID> = None;
        let mut lowest_hit_points: u32 = u32::MAX;
        for enemy in self.standing_enemies_of(combatant_id) {
            let can_attack_this_turn: bool =
                self.attack_reaching(combatant_id, enemy.id()).is_some()
                    || self
                        .cheapest_spot_next_to(combatant_id, enemy.id())
                        .is_some();
            if can_attack_this_turn && enemy.hit_points().current() < lowest_hit_points {
                weakest_enemy_id = Some(enemy.id());
                lowest_hit_points = enemy.hit_points().current();
            }
        }

        if weakest_enemy_id.is_some() {
            return weakest_enemy_id;
        }
        self.nearest_enemy_of(combatant_id)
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

    fn standing_enemies_of(&self, combatant_id: CombatantID) -> Vec<&Combatant> {
        let combatant: &Combatant = self.combatant(combatant_id);
        let mut standing_enemies: Vec<&Combatant> = Vec::new();
        for other_combatant in self.battle.combatants() {
            if other_combatant.side_id() != combatant.side_id() && !other_combatant.is_down() {
                standing_enemies.push(other_combatant);
            }
        }
        standing_enemies
    }

    fn nearest_enemy_of(&self, combatant_id: CombatantID) -> Option<CombatantID> {
        let position: Position = self.combatant(combatant_id).position();
        let mut nearest_enemy_id: Option<CombatantID> = None;
        let mut nearest_distance_in_feet: u32 = u32::MAX;
        for enemy in self.standing_enemies_of(combatant_id) {
            let distance_in_feet: u32 = self
                .battle
                .battlefield()
                .distance_in_feet(position, enemy.position());
            if distance_in_feet < nearest_distance_in_feet {
                nearest_enemy_id = Some(enemy.id());
                nearest_distance_in_feet = distance_in_feet;
            }
        }
        nearest_enemy_id
    }

    fn distance_to_nearest_enemy_in_feet(
        &self,
        combatant_id: CombatantID,
        position: Position,
    ) -> u32 {
        let mut nearest_distance_in_feet: u32 = u32::MAX;
        for enemy in self.standing_enemies_of(combatant_id) {
            let distance_in_feet: u32 = self
                .battle
                .battlefield()
                .distance_in_feet(position, enemy.position());
            nearest_distance_in_feet = nearest_distance_in_feet.min(distance_in_feet);
        }
        nearest_distance_in_feet
    }

    fn attack_reaching(&self, combatant_id: CombatantID, target_id: CombatantID) -> Option<usize> {
        let distance_in_feet: u32 = self.battle.battlefield().distance_in_feet(
            self.combatant(combatant_id).position(),
            self.combatant(target_id).position(),
        );
        for (attack_index, attack) in self.attacks_of(combatant_id).iter().enumerate() {
            if attack.range.can_reach(distance_in_feet) {
                return Some(attack_index);
            }
        }
        None
    }

    fn has_ranged_attack(&self, combatant_id: CombatantID) -> bool {
        for attack in self.attacks_of(combatant_id) {
            if attack.range.is_ranged() {
                return true;
            }
        }
        false
    }

    fn attacks_of(&self, combatant_id: CombatantID) -> &[AttackDefinition] {
        &self.combatant(combatant_id).stat_block().attacks
    }

    fn can_keep_acting(&self, combatant_id: CombatantID) -> bool {
        self.has_turn(combatant_id) && self.combatant(combatant_id).can_act()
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
        self.take_every_opportunity_attack();
    }

    fn take_every_opportunity_attack(&mut self) {
        while let Some((combatant_id, attack_index)) = self.next_opportunity_attack() {
            self.battle
                .submit(Intent::TakeOpportunityAttack {
                    combatant_id,
                    attack_index,
                })
                .expect("an offered opportunity attack can be taken");
        }
    }

    fn next_opportunity_attack(&self) -> Option<(CombatantID, usize)> {
        let interrupted_move: &InterruptedMove = self.battle.interrupted_move()?;
        let offer: &OpportunityAttackOffer = interrupted_move.offers().first()?;
        let attack_index: usize = *offer.attack_indices().first()?;
        Some((offer.reactor_id(), attack_index))
    }
}
