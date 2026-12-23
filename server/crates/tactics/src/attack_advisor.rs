use rules::actions::ActionOption;
use rules::attacks::{AttackCost, AttackDefinition, Multiattack};
use rules::battlefields::Position;
use rules::combat::{Intent, TurnState};
use rules::combatants::{Combatant, CreatureTrait};

use crate::effect_appraiser::EffectAppraiser;
use crate::hit_chance::HitChance;
use crate::ranked_intent::RankedIntent;
use crate::surroundings::Surroundings;

pub(crate) struct AttackAdvisor<'battle> {
    surroundings: Surroundings<'battle>,
    turn: &'battle TurnState,
}

impl<'battle> AttackAdvisor<'battle> {
    const TENTHS_WHEN_WALKING_FIRST: i64 = 9;
    const TENTHS_WHEN_CHARGING_FIRST: i64 = 8;
    const TENTHS_WHEN_LEAVING_AN_ENEMY: i64 = 6;
    const TENTHS: i64 = 10;

    pub fn new(
        surroundings: Surroundings<'battle>,
        turn: &'battle TurnState,
    ) -> AttackAdvisor<'battle> {
        AttackAdvisor { surroundings, turn }
    }

    pub fn ranked_attacks(&self) -> Vec<RankedIntent> {
        let mut ranked_attacks: Vec<RankedIntent> = Vec::new();
        for enemy in self.surroundings.standing_enemies() {
            for (attack_index, attack) in self.usable_attacks() {
                if !attack.range.can_reach(self.surroundings.distance_to(enemy)) {
                    continue;
                }
                ranked_attacks.push(RankedIntent {
                    value: self.value_of_attacking(attack, enemy),
                    intent: Intent::Attack {
                        attacker_id: self.surroundings.combatant.id(),
                        target_id: enemy.id(),
                        attack_index,
                    },
                });
            }
        }
        ranked_attacks
    }

    pub fn value_of_attacks_after(&self, option_name: &str) -> i64 {
        let multiattack: &Multiattack = &self.surroundings.combatant.stat_block().multiattack;
        if self.turn.has_used_action() || !multiattack.includes(option_name) {
            return 0;
        }
        let following_attacks: Multiattack = multiattack.after_use_of(option_name);
        let mut best_value: i64 = 0;
        for enemy in self.surroundings.standing_enemies() {
            for (_, attack) in self.usable_attacks() {
                if following_attacks.includes(&attack.name)
                    && attack.range.can_reach(self.surroundings.distance_to(enemy))
                {
                    best_value = best_value.max(AttackAdvisor::value_of_one_attack(
                        self.surroundings,
                        attack,
                        enemy,
                    ));
                }
            }
        }
        best_value * i64::from(following_attacks.attack_count())
    }

    pub fn ranked_moves_into_reach(&self) -> Vec<RankedIntent> {
        let mut ranked_moves: Vec<RankedIntent> = Vec::new();
        let is_next_to_an_enemy: bool = match self.surroundings.nearest_enemy() {
            Some(nearest_enemy) => self.surroundings.is_next_to(nearest_enemy),
            None => false,
        };
        for enemy in self.surroundings.standing_enemies() {
            let best_melee_value: i64 = self.best_melee_value_against(enemy);
            if best_melee_value <= 0 || self.surroundings.is_next_to(enemy) {
                continue;
            }

            if let Some(spot) = self.surroundings.cheapest_spot_next_to(enemy) {
                let tenths: i64 = if is_next_to_an_enemy && !self.turn.has_disengaged() {
                    AttackAdvisor::TENTHS_WHEN_LEAVING_AN_ENEMY
                } else {
                    AttackAdvisor::TENTHS_WHEN_WALKING_FIRST
                };
                ranked_moves.push(RankedIntent {
                    value: best_melee_value * tenths / AttackAdvisor::TENTHS,
                    intent: Intent::Move {
                        combatant_id: self.surroundings.combatant.id(),
                        waypoints: vec![spot],
                    },
                });
            } else if let Some(charge) = self.charge_at(enemy) {
                ranked_moves.push(RankedIntent {
                    value: best_melee_value * AttackAdvisor::TENTHS_WHEN_CHARGING_FIRST
                        / AttackAdvisor::TENTHS,
                    intent: charge,
                });
            }
        }
        ranked_moves
    }

    pub fn has_attack_in_reach(&self) -> bool {
        !self.ranked_attacks().is_empty()
    }

    pub fn best_opportunity_attack(
        surroundings: Surroundings<'battle>,
        target: &Combatant,
        attack_indices: &[usize],
    ) -> usize {
        let mut best_attack_index: usize = 0;
        let mut best_value: i64 = i64::MIN;
        for attack_index in attack_indices {
            if let Some(attack) = surroundings.combatant.attack(*attack_index) {
                let value: i64 = AttackAdvisor::value_of_one_attack(surroundings, attack, target);
                if value > best_value {
                    best_attack_index = *attack_index;
                    best_value = value;
                }
            }
        }
        best_attack_index
    }

    fn charge_at(&self, enemy: &Combatant) -> Option<Intent> {
        let combatant: &Combatant = self.surroundings.combatant;
        if !combatant.has_trait(CreatureTrait::Aggressive) || self.turn.has_used_bonus_action() {
            return None;
        }

        let speed_in_feet: u32 = combatant.speed_in_feet(self.surroundings.battle.ruleset());
        let distance_in_reach: u32 = speed_in_feet
            + self.turn.remaining_movement_in_feet()
            + Surroundings::SPOT_SPACING_IN_FEET;
        if self.surroundings.distance_to(enemy) > distance_in_reach {
            return None;
        }

        if let Some(step) = self.surroundings.furthest_step_toward(enemy) {
            return Some(Intent::Move {
                combatant_id: combatant.id(),
                waypoints: vec![step],
            });
        }
        let spot: Position = self.surroundings.closest_aggressive_spot(enemy)?;
        Some(Intent::MoveAggressively {
            combatant_id: combatant.id(),
            target_id: enemy.id(),
            waypoints: vec![spot],
        })
    }

    fn best_melee_value_against(&self, enemy: &Combatant) -> i64 {
        let mut best_value: i64 = 0;
        for (_, attack) in self.usable_attacks() {
            if !attack.range.is_ranged() {
                best_value = best_value.max(self.value_of_attacking(attack, enemy));
            }
        }
        best_value
    }

    fn usable_attacks(&self) -> Vec<(usize, &'battle AttackDefinition)> {
        let mut usable_attacks: Vec<(usize, &AttackDefinition)> = Vec::new();
        for (attack_index, attack) in self
            .surroundings
            .combatant
            .stat_block()
            .attacks
            .iter()
            .enumerate()
        {
            let is_expended: bool = self
                .surroundings
                .combatant
                .has_expended(ActionOption::Attack { attack_index });
            if !is_expended && self.is_attack_left(attack) {
                usable_attacks.push((attack_index, attack));
            }
        }
        usable_attacks
    }

    fn is_attack_left(&self, attack: &AttackDefinition) -> bool {
        match attack.cost {
            AttackCost::Action => {
                !self.turn.has_used_action() || self.turn.remaining_attacks().includes(&attack.name)
            }
            AttackCost::BonusAction => !self.turn.has_used_bonus_action(),
            AttackCost::BonusActionAfterAttack => {
                !self.turn.has_used_bonus_action() && self.turn.has_attacked()
            }
        }
    }

    fn value_of_attacking(&self, attack: &AttackDefinition, target: &Combatant) -> i64 {
        let mut attack_count: u32 = 1;
        let multiattack = &self.surroundings.combatant.stat_block().multiattack;
        if attack.cost == AttackCost::Action
            && !self.turn.has_used_action()
            && multiattack.includes(&attack.name)
        {
            attack_count = 0;
            for part in multiattack.parts() {
                attack_count += part.count;
            }
        }
        AttackAdvisor::value_of_one_attack(self.surroundings, attack, target)
            * i64::from(attack_count)
    }

    pub fn value_of_one_attack(
        surroundings: Surroundings<'battle>,
        attack: &AttackDefinition,
        target: &Combatant,
    ) -> i64 {
        let mut hit_chance: HitChance = HitChance::of_attack(
            surroundings
                .combatant
                .attack_roll_bonus(attack, surroundings.battle.ruleset()),
            target.armor_class(),
        );
        if AttackAdvisor::is_hindered(surroundings, attack, target) {
            hit_chance = hit_chance.with_disadvantage();
        }
        EffectAppraiser::new(surroundings).value_of(&attack.hit_effects, target, hit_chance)
    }

    fn is_hindered(
        surroundings: Surroundings<'battle>,
        attack: &AttackDefinition,
        target: &Combatant,
    ) -> bool {
        if !attack.range.is_ranged() {
            return false;
        }
        let is_threatened: bool = match surroundings.nearest_enemy() {
            Some(nearest_enemy) => surroundings.is_next_to(nearest_enemy),
            None => false,
        };
        is_threatened
            || attack
                .range
                .is_beyond_normal_range(surroundings.distance_to(target))
    }
}
