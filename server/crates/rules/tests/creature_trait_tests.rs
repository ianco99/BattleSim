mod fixtures;

use fixtures::StatBlockBuilder;
use rules::attacks::{AttackRange, DamageAffinities, DamageType};
use rules::battlefields::{GridBattlefield, Position};
use rules::combat::{Battle, BattleEvent, DungeonMasterCommand, Intent, RuleViolation};
use rules::combatants::{Combatant, CombatantID, CreatureTrait, LifeState, SideID};
use rules::conditions::Condition;
use rules::dice::{D20Roll, DiceExpression, DiceRoller};
use rules::effects::Effect;
use rules::rulesets::Edition;

const HIT: u32 = 15;
const CRITICAL_HIT: u32 = 20;
const MISS: u32 = 2;
const ZOMBIE_HIT_POINTS: u32 = 10;
const LARGE_DAMAGE: &str = "1d8+12";

fn cell(column: u32, row: u32) -> Position {
    GridBattlefield::position_of_cell(column, row)
}

fn damage(dice: &str, damage_type: DamageType) -> Effect {
    Effect::Damage {
        dice: DiceExpression::parse(dice).unwrap(),
        damage_type,
    }
}

struct Fight {
    battle: Battle,
    combatant_ids: Vec<CombatantID>,
}

impl Fight {
    fn start(combatants: Vec<(u32, StatBlockBuilder, Position)>, dice: &[u32]) -> Fight {
        let mut die_results: Vec<u32> = Vec::new();
        for combatant_index in 0..combatants.len() {
            die_results.push(20 - u32::try_from(combatant_index).unwrap());
        }
        die_results.extend_from_slice(dice);
        let mut battle: Battle = Battle::new(
            Edition::Srd51.create_ruleset(),
            Box::new(GridBattlefield::new(30, 30)),
            DiceRoller::preset(die_results),
        );
        let mut combatant_ids: Vec<CombatantID> = Vec::new();
        for (side, stat_block, position) in combatants {
            combatant_ids.push(
                battle
                    .add_combatant(SideID::new(side), stat_block.build(), position)
                    .unwrap(),
            );
        }
        battle.start().unwrap();
        Fight {
            battle,
            combatant_ids,
        }
    }

    fn attack(&mut self) -> Vec<BattleEvent> {
        self.battle
            .submit(Intent::Attack {
                attacker_id: self.combatant_ids[0],
                target_id: self.combatant_ids[1],
                attack_index: 0,
            })
            .unwrap()
    }

    fn move_aggressively(
        &mut self,
        waypoints: Vec<Position>,
    ) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::MoveAggressively {
            combatant_id: self.combatant_ids[0],
            target_id: self.combatant_ids[1],
            waypoints,
        })
    }

    fn command(&mut self, command: DungeonMasterCommand) {
        self.battle.submit_dungeon_master_command(command).unwrap();
    }

    fn combatant(&self, combatant_index: usize) -> &Combatant {
        self.battle
            .combatant(self.combatant_ids[combatant_index])
            .unwrap()
    }
}

fn wolf() -> StatBlockBuilder {
    StatBlockBuilder::new("Wolf")
        .hit_points(20)
        .creature_trait(CreatureTrait::PackTactics)
}

fn person(name: &str) -> StatBlockBuilder {
    StatBlockBuilder::new(name).hit_points(50).armor_class(15)
}

fn attack_roll_in(events: &[BattleEvent]) -> D20Roll {
    for event in events {
        if let BattleEvent::AttackRolled { attack_roll, .. } = event {
            return *attack_roll;
        }
    }
    panic!("nobody attacked");
}

fn wolf_attack_with_ally_at(ally: StatBlockBuilder, ally_position: Position) -> D20Roll {
    let mut fight: Fight = Fight::start(
        vec![
            (0, wolf(), cell(5, 5)),
            (1, person("Prey"), cell(6, 5)),
            (0, ally, ally_position),
        ],
        &[MISS, MISS],
    );
    attack_roll_in(&fight.attack())
}

#[test]
fn pack_tactics_gives_advantage_with_an_ally_next_to_the_target() {
    let attack_roll: D20Roll = wolf_attack_with_ally_at(person("Bandit"), cell(7, 6));

    assert!(matches!(attack_roll, D20Roll::Advantage { .. }));
}

#[test]
fn pack_tactics_needs_the_ally_to_be_within_five_feet_of_the_target() {
    let attack_roll: D20Roll = wolf_attack_with_ally_at(person("Bandit"), cell(8, 5));

    assert!(matches!(attack_roll, D20Roll::Normal { .. }));
}

#[test]
fn an_ally_next_to_the_wolf_but_not_the_target_does_not_help() {
    let attack_roll: D20Roll = wolf_attack_with_ally_at(person("Bandit"), cell(4, 5));

    assert!(matches!(attack_roll, D20Roll::Normal { .. }));
}

#[test]
fn an_incapacitated_ally_does_not_help_with_pack_tactics() {
    let mut fight: Fight = Fight::start(
        vec![
            (0, wolf(), cell(5, 5)),
            (1, person("Prey"), cell(6, 5)),
            (0, wolf(), cell(7, 5)),
        ],
        &[MISS],
    );
    fight.command(DungeonMasterCommand::ApplyCondition {
        combatant_id: fight.combatant_ids[2],
        condition: Condition::Stunned,
    });

    assert!(matches!(
        attack_roll_in(&fight.attack()),
        D20Roll::Normal { .. }
    ));
}

#[test]
fn an_enemy_of_the_wolf_next_to_the_target_does_not_help_with_pack_tactics() {
    let mut fight: Fight = Fight::start(
        vec![
            (0, wolf(), cell(5, 5)),
            (1, person("Prey"), cell(6, 5)),
            (1, person("Friend of the Prey"), cell(7, 5)),
        ],
        &[MISS],
    );

    assert!(matches!(
        attack_roll_in(&fight.attack()),
        D20Roll::Normal { .. }
    ));
}

#[test]
fn a_creature_without_pack_tactics_gets_nothing_from_its_allies() {
    let mut fight: Fight = Fight::start(
        vec![
            (0, person("Bandit"), cell(5, 5)),
            (1, person("Prey"), cell(6, 5)),
            (0, wolf(), cell(7, 5)),
        ],
        &[MISS],
    );

    assert!(matches!(
        attack_roll_in(&fight.attack()),
        D20Roll::Normal { .. }
    ));
}

fn zombie() -> StatBlockBuilder {
    StatBlockBuilder::new("Zombie")
        .hit_points(ZOMBIE_HIT_POINTS)
        .creature_trait(CreatureTrait::UndeadFortitude)
}

fn attack_on(zombie: StatBlockBuilder, hit_effects: Vec<Effect>, dice: &[u32]) -> Fight {
    let mut fight: Fight = Fight::start(
        vec![
            (0, person("Hero").hit_effects(hit_effects), cell(5, 5)),
            (1, zombie, cell(6, 5)),
            (1, person("Bystander"), cell(20, 20)),
        ],
        dice,
    );
    fight.attack();
    fight
}

fn saving_throw_difficulty_class_in(fight: &Fight) -> Option<u32> {
    for event in fight.battle.event_log() {
        if let BattleEvent::SavingThrowRolled { saving_throw, .. } = event {
            return Some(saving_throw.difficulty_class);
        }
    }
    None
}

#[test]
fn undead_fortitude_leaves_the_zombie_at_one_hit_point() {
    let fight: Fight = attack_on(
        zombie().constitution(16),
        vec![damage("1d8+3", DamageType::Slashing)],
        &[HIT, 8, 13],
    );

    assert_eq!(saving_throw_difficulty_class_in(&fight), Some(16));
    assert_eq!(fight.combatant(1).hit_points().current(), 1);
    assert_eq!(fight.combatant(1).life_state(), LifeState::Alive);
}

#[test]
fn a_zombie_that_fails_the_saving_throw_dies() {
    let fight: Fight = attack_on(
        zombie().constitution(16),
        vec![damage("1d8+3", DamageType::Slashing)],
        &[HIT, 8, 12],
    );

    assert_eq!(saving_throw_difficulty_class_in(&fight), Some(16));
    assert_eq!(fight.combatant(1).life_state(), LifeState::Dead);
}

#[test]
fn undead_fortitude_waits_until_the_damage_would_drop_the_zombie() {
    let fight: Fight = attack_on(
        zombie(),
        vec![damage("1d8", DamageType::Slashing)],
        &[HIT, 8],
    );

    assert_eq!(saving_throw_difficulty_class_in(&fight), None);
    assert_eq!(fight.combatant(1).hit_points().current(), 2);
}

#[test]
fn a_critical_hit_ignores_undead_fortitude() {
    let fight: Fight = attack_on(
        zombie(),
        vec![damage("1d8", DamageType::Slashing)],
        &[CRITICAL_HIT, 8, 8],
    );

    assert_eq!(saving_throw_difficulty_class_in(&fight), None);
    assert_eq!(fight.combatant(1).life_state(), LifeState::Dead);
}

#[test]
fn radiant_damage_ignores_undead_fortitude() {
    let fight: Fight = attack_on(
        zombie(),
        vec![
            damage("1d8+3", DamageType::Slashing),
            damage("1d4", DamageType::Radiant),
        ],
        &[HIT, 8, 1],
    );

    assert_eq!(saving_throw_difficulty_class_in(&fight), None);
    assert_eq!(fight.combatant(1).life_state(), LifeState::Dead);
}

#[test]
fn undead_fortitude_uses_the_damage_after_resistance() {
    let fight: Fight = attack_on(
        zombie().damage_affinities(DamageAffinities {
            resistances: vec![DamageType::Slashing],
            ..DamageAffinities::default()
        }),
        vec![damage(LARGE_DAMAGE, DamageType::Slashing)],
        &[HIT, 8, 15],
    );

    assert_eq!(saving_throw_difficulty_class_in(&fight), Some(15));
    assert_eq!(fight.combatant(1).hit_points().current(), 1);
}

#[test]
fn undead_fortitude_also_holds_against_damage_far_beyond_zero() {
    let fight: Fight = attack_on(
        zombie().constitution(30),
        vec![damage("1d8+12", DamageType::Slashing)],
        &[HIT, 8, 15],
    );

    assert_eq!(saving_throw_difficulty_class_in(&fight), Some(25));
    assert_eq!(fight.combatant(1).life_state(), LifeState::Alive);
}

#[test]
fn undead_fortitude_can_hold_more_than_once() {
    let mut fight: Fight = attack_on(
        zombie(),
        vec![damage("1d8+3", DamageType::Slashing)],
        &[HIT, 8, 16, 20, 7],
    );
    assert_eq!(fight.combatant(1).hit_points().current(), 1);

    fight.command(DungeonMasterCommand::DealDamage {
        combatant_id: fight.combatant_ids[1],
        amount: 3,
        damage_type: DamageType::Fire,
    });
    assert_eq!(fight.combatant(1).hit_points().current(), 1);

    fight.command(DungeonMasterCommand::DealDamage {
        combatant_id: fight.combatant_ids[1],
        amount: 3,
        damage_type: DamageType::Fire,
    });
    assert_eq!(fight.combatant(1).life_state(), LifeState::Dead);
}

fn orc() -> StatBlockBuilder {
    StatBlockBuilder::new("Orc")
        .hit_points(20)
        .creature_trait(CreatureTrait::Aggressive)
}

fn orc_and_prey_at(prey_position: Position) -> Fight {
    Fight::start(
        vec![(0, orc(), cell(0, 5)), (1, person("Prey"), prey_position)],
        &[],
    )
}

#[test]
fn aggressive_moves_up_to_the_speed_without_spending_the_turns_movement() {
    let mut fight: Fight = orc_and_prey_at(cell(15, 5));

    fight.move_aggressively(vec![cell(6, 5)]).unwrap();

    assert_eq!(fight.combatant(0).position(), cell(6, 5));
    assert!(fight.battle.active_turns()[0].has_used_bonus_action());
    assert!(!fight.battle.active_turns()[0].has_used_action());
    assert_eq!(
        fight.battle.active_turns()[0].remaining_movement_in_feet(),
        30
    );
}

#[test]
fn aggressive_goes_no_further_than_the_speed() {
    let mut fight: Fight = orc_and_prey_at(cell(15, 5));

    assert_eq!(
        fight.move_aggressively(vec![cell(7, 5)]),
        Err(RuleViolation::NotEnoughMovement {
            combatant_id: fight.combatant_ids[0],
            movement_cost_in_feet: 35,
            remaining_movement_in_feet: 30,
        })
    );
}

#[test]
fn an_aggressive_move_has_to_bring_the_orc_closer() {
    for waypoints in [
        vec![cell(0, 8)],
        vec![cell(5, 5), cell(4, 5)],
        vec![cell(0, 6), cell(0, 5)],
    ] {
        let mut fight: Fight = orc_and_prey_at(cell(15, 5));

        assert_eq!(
            fight.move_aggressively(waypoints),
            Err(RuleViolation::NotApproachingTarget {
                combatant_id: fight.combatant_ids[0],
                target_id: fight.combatant_ids[1],
            })
        );
    }
}

#[test]
fn an_aggressive_move_can_step_around_an_obstacle() {
    let mut fight: Fight = Fight::start(
        vec![
            (0, orc(), cell(0, 5)),
            (1, person("Prey"), cell(15, 5)),
            (1, person("Obstacle"), cell(1, 5)),
        ],
        &[],
    );

    fight
        .move_aggressively(vec![cell(0, 4), cell(1, 4)])
        .unwrap();

    assert_eq!(fight.combatant(0).position(), cell(1, 4));
}

#[test]
fn aggressive_needs_the_trait_a_visible_enemy_and_an_unused_bonus_action() {
    let mut without_trait: Fight = Fight::start(
        vec![
            (0, person("Bandit"), cell(0, 5)),
            (1, person("Prey"), cell(15, 5)),
        ],
        &[],
    );
    assert_eq!(
        without_trait.move_aggressively(vec![cell(3, 5)]),
        Err(RuleViolation::MissingTrait {
            combatant_id: without_trait.combatant_ids[0],
            creature_trait: CreatureTrait::Aggressive,
        })
    );

    let mut unseen: Fight = orc_and_prey_at(cell(15, 5));
    unseen.command(DungeonMasterCommand::ApplyCondition {
        combatant_id: unseen.combatant_ids[1],
        condition: Condition::Invisible,
    });
    assert_eq!(
        unseen.move_aggressively(vec![cell(3, 5)]),
        Err(RuleViolation::CannotSeeTarget {
            combatant_id: unseen.combatant_ids[0],
            target_id: unseen.combatant_ids[1],
        })
    );

    let mut toward_an_ally: Fight = Fight::start(
        vec![
            (0, orc(), cell(0, 5)),
            (0, person("Ally"), cell(15, 5)),
            (1, person("Prey"), cell(20, 5)),
        ],
        &[],
    );
    assert_eq!(
        toward_an_ally.move_aggressively(vec![cell(3, 5)]),
        Err(RuleViolation::TargetIsNotAnEnemy {
            combatant_id: toward_an_ally.combatant_ids[0],
            target_id: toward_an_ally.combatant_ids[1],
        })
    );

    let mut twice: Fight = orc_and_prey_at(cell(15, 5));
    twice.move_aggressively(vec![cell(3, 5)]).unwrap();
    assert_eq!(
        twice.move_aggressively(vec![cell(6, 5)]),
        Err(RuleViolation::BonusActionAlreadyUsed {
            combatant_id: twice.combatant_ids[0],
        })
    );
}

#[test]
fn an_aggressive_move_interrupted_by_a_reaction_still_costs_no_movement() {
    let mut fight: Fight = Fight::start(
        vec![
            (0, orc(), cell(0, 5)),
            (1, person("Prey"), cell(15, 5)),
            (
                1,
                person("Guard").attack_range(AttackRange::Melee { reach_in_feet: 5 }),
                cell(2, 6),
            ),
        ],
        &[MISS],
    );

    fight.move_aggressively(vec![cell(6, 5)]).unwrap();
    assert_eq!(fight.combatant(0).position(), cell(3, 5));
    fight
        .battle
        .submit(Intent::TakeOpportunityAttack {
            combatant_id: fight.combatant_ids[2],
            attack_index: 0,
        })
        .unwrap();

    assert_eq!(fight.combatant(0).position(), cell(6, 5));
    assert_eq!(
        fight.battle.active_turns()[0].remaining_movement_in_feet(),
        30
    );
}
