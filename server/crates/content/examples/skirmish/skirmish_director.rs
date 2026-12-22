use rules::actions::{ActionAim, ActionCost, ActionOption, BasicAction};
use rules::attacks::AttackDefinition;
use rules::battlefields::Position;
use rules::combat::{
    Battle, Intent, InterruptedMove, OpportunityAttackOffer, ReactionSpellOffer, RuleViolation,
    TurnState,
};
use rules::combatants::{Combatant, CombatantID, CreatureTrait};
use rules::conditions::{ActiveCondition, Condition};

use crate::event_printer::EventPrinter;
use crate::spell_advisor::SpellAdvisor;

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
        while let Some(active_turn) = self.battle.active_turns().first() {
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
            self.struggle_free(combatant_id);
            self.stand_up_if_prone(combatant_id);
            self.slip_out_of_melee(combatant_id);
            self.hide_before_shooting(combatant_id);
            self.heal_an_ally(combatant_id);
            self.fight(combatant_id);
        }

        if self.has_turn(combatant_id) {
            self.submit(Intent::EndTurn { combatant_id });
        }
    }

    fn heal_an_ally(&mut self, combatant_id: CombatantID) {
        let healing_spell: Option<Intent> =
            SpellAdvisor::new(&self.battle, self.combatant(combatant_id)).best_healing_spell();
        if let Some(healing_spell) = healing_spell {
            self.submit(healing_spell);
        }
    }

    fn cast_fighting_spells(&mut self, combatant_id: CombatantID) {
        while self.can_keep_acting(combatant_id)
            && let Some(fighting_spell) =
                SpellAdvisor::new(&self.battle, self.combatant(combatant_id)).best_fighting_spell()
        {
            self.submit(fighting_spell);
        }
    }

    fn fight(&mut self, combatant_id: CombatantID) {
        let had_used_action: bool = self.has_used_action(combatant_id);
        self.cast_fighting_spells(combatant_id);
        let has_cast_with_action: bool = !had_used_action && self.has_used_action(combatant_id);
        if has_cast_with_action || !self.can_keep_acting(combatant_id) {
            return;
        }

        let target_id: CombatantID = match self.choose_target_for(combatant_id) {
            Some(target_id) => target_id,
            None => return,
        };

        if let Some(special_action_index) = self.special_action_reaching(combatant_id, target_id) {
            self.submit(Intent::UseSpecialAction {
                combatant_id,
                special_action_index,
                aim: ActionAim::Creatures {
                    target_ids: vec![target_id],
                },
            });
            return;
        }

        self.charge(combatant_id, target_id);
        if self.can_keep_acting(combatant_id)
            && self.attack_reaching(combatant_id, target_id).is_none()
        {
            self.approach(combatant_id, target_id);
        }

        if self.can_keep_acting(combatant_id)
            && !self.has_used_action(combatant_id)
            && self.attack_reaching(combatant_id, target_id).is_none()
        {
            self.submit(Intent::Dash {
                combatant_id,
                action_cost: ActionCost::Action,
            });
            self.approach(combatant_id, target_id);
        }

        while self.can_keep_acting(combatant_id)
            && !self.combatant(target_id).is_down()
            && let Some(attack_index) = self.attack_reaching(combatant_id, target_id)
        {
            self.submit(Intent::Attack {
                attacker_id: combatant_id,
                target_id,
                attack_index,
            });
        }
    }

    fn struggle_free(&mut self, combatant_id: CombatantID) {
        for enemy in self.standing_enemies_of(combatant_id) {
            if self.attack_reaching(combatant_id, enemy.id()).is_some() {
                return;
            }
        }

        while let Some(active_condition) = self.binding_condition_of(combatant_id) {
            let condition: Condition = active_condition.condition();
            if active_condition.ending().escape_check().is_some() {
                self.submit(Intent::BreakFree {
                    combatant_id,
                    condition,
                });
                return;
            }

            let attack_index: usize = match self.attack_reaching(combatant_id, combatant_id) {
                Some(attack_index) => attack_index,
                None => return,
            };
            self.submit(Intent::AttackBinding {
                attacker_id: combatant_id,
                bound_combatant_id: combatant_id,
                condition,
                attack_index,
            });
        }
    }

    fn binding_condition_of(&self, combatant_id: CombatantID) -> Option<&ActiveCondition> {
        self.combatant(combatant_id).conditions().all().iter().find(
            |active_condition: &&ActiveCondition| active_condition.ending().binding().is_some(),
        )
    }

    fn charge(&mut self, combatant_id: CombatantID, target_id: CombatantID) {
        let is_aggressive: bool = self
            .combatant(combatant_id)
            .has_trait(CreatureTrait::Aggressive);
        if is_aggressive && !self.is_next_to(combatant_id, target_id) {
            self.approach(combatant_id, target_id);
            if self.can_keep_acting(combatant_id) && !self.is_next_to(combatant_id, target_id) {
                self.approach_aggressively(combatant_id, target_id);
            }
        }
    }

    fn is_next_to(&self, combatant_id: CombatantID, target_id: CombatantID) -> bool {
        self.battle.battlefield().distance_in_feet(
            self.combatant(combatant_id).position(),
            self.combatant(target_id).position(),
        ) <= SkirmishDirector::SPOT_SPACING_IN_FEET
    }

    fn approach_aggressively(&mut self, combatant_id: CombatantID, target_id: CombatantID) {
        let start: Position = self.combatant(combatant_id).position();
        let target_position: Position = self.combatant(target_id).position();
        let mut spots: Vec<Position> = SkirmishDirector::spots_next_to(target_position);
        spots.extend(
            self.battle
                .battlefield()
                .steps_between(start, target_position),
        );

        let mut closest_spot: Option<Position> = None;
        let mut shortest_distance_in_feet: u32 = u32::MAX;
        for spot in spots {
            let distance_in_feet: u32 = self
                .battle
                .battlefield()
                .distance_in_feet(spot, target_position);
            if distance_in_feet < shortest_distance_in_feet
                && self
                    .battle
                    .plan_aggressive_move(combatant_id, target_id, &[spot])
                    .is_ok()
            {
                closest_spot = Some(spot);
                shortest_distance_in_feet = distance_in_feet;
            }
        }

        if let Some(closest_spot) = closest_spot {
            self.submit(Intent::MoveAggressively {
                combatant_id,
                target_id,
                waypoints: vec![closest_spot],
            });
        }
    }

    fn stand_up_if_prone(&mut self, combatant_id: CombatantID) {
        let combatant: &Combatant = self.combatant(combatant_id);
        if combatant.conditions().has(Condition::Prone) && combatant.can_move(self.battle.ruleset())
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
            if attack.range.can_reach(distance_in_feet)
                && self.is_attack_left(combatant_id, attack)
                && self.is_worth_using(
                    combatant_id,
                    target_id,
                    ActionOption::Attack { attack_index },
                )
            {
                return Some(attack_index);
            }
        }
        None
    }

    fn special_action_reaching(
        &self,
        combatant_id: CombatantID,
        target_id: CombatantID,
    ) -> Option<usize> {
        let combatant: &Combatant = self.combatant(combatant_id);
        let target: &Combatant = self.combatant(target_id);
        if self.has_used_action(combatant_id) || !combatant.can_see(target, self.battle.ruleset()) {
            return None;
        }

        let distance_in_feet: u32 = self
            .battle
            .battlefield()
            .distance_in_feet(combatant.position(), target.position());
        for (special_action_index, special_action) in
            combatant.stat_block().special_actions.iter().enumerate()
        {
            if distance_in_feet <= special_action.range_in_feet
                && self.is_worth_using(
                    combatant_id,
                    target_id,
                    ActionOption::SpecialAction {
                        special_action_index,
                    },
                )
            {
                return Some(special_action_index);
            }
        }
        None
    }

    fn is_attack_left(&self, combatant_id: CombatantID, attack: &AttackDefinition) -> bool {
        match self.active_turn_of(combatant_id) {
            Some(active_turn) => {
                !active_turn.has_used_action()
                    || active_turn.remaining_attacks().includes(&attack.name)
            }
            None => false,
        }
    }

    fn is_worth_using(
        &self,
        combatant_id: CombatantID,
        target_id: CombatantID,
        action_option: ActionOption,
    ) -> bool {
        let combatant: &Combatant = self.combatant(combatant_id);
        let has_to_recharge: bool = combatant.recharge_of(action_option).is_some();
        let is_target_restrained: bool = self
            .combatant(target_id)
            .conditions()
            .has(Condition::Restrained);
        !combatant.has_expended(action_option) && !(has_to_recharge && is_target_restrained)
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

    fn active_turn_of(&self, combatant_id: CombatantID) -> Option<&TurnState> {
        self.battle
            .active_turns()
            .iter()
            .find(|active_turn: &&TurnState| active_turn.combatant_id() == combatant_id)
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
        while let Some(reaction) = self.next_reaction() {
            self.battle
                .submit(reaction)
                .expect("an offered reaction can be answered");
        }
    }

    fn next_reaction(&self) -> Option<Intent> {
        if let Some(interrupted_action) = self.battle.interrupted_action() {
            let offer: &ReactionSpellOffer = interrupted_action.offers().first()?;
            return Some(
                SpellAdvisor::new(&self.battle, self.combatant(offer.reactor_id()))
                    .answer_to_offered_spells(offer.spell_indices()),
            );
        }

        let (combatant_id, attack_index): (CombatantID, usize) = self.next_opportunity_attack()?;
        Some(Intent::TakeOpportunityAttack {
            combatant_id,
            attack_index,
        })
    }

    fn next_opportunity_attack(&self) -> Option<(CombatantID, usize)> {
        let interrupted_move: &InterruptedMove = self.battle.interrupted_move()?;
        let offer: &OpportunityAttackOffer = interrupted_move.offers().first()?;
        let attack_index: usize = *offer.attack_indices().first()?;
        Some((offer.reactor_id(), attack_index))
    }
}
