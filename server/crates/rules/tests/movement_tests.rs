mod fixtures;

use fixtures::StatBlockBuilder;
use rules::actions::ActionCost;
use rules::attacks::{AttackRange, DamageType};
use rules::battlefields::{GridBattlefield, Position, PositionError, SketchBattlefield};
use rules::combat::{Battle, BattleEvent, DungeonMasterCommand, Intent, RuleViolation};
use rules::combatants::{CombatantID, LifeState, SideID};
use rules::dice::DiceRoller;
use rules::rulesets::Edition;

const GRID_COLUMNS: u32 = 20;
const GRID_ROWS: u32 = 20;
const HEROES: u32 = 0;
const MONSTERS: u32 = 1;
const SCOUT_SPEED_IN_FEET: u32 = 30;
const GOBLIN_MAXIMUM_HIT_POINTS: u32 = 10;

fn cell(column: u32, row: u32) -> Position {
    GridBattlefield::position_of_cell(column, row)
}

struct Clearing {
    battle: Battle,
    scout_id: CombatantID,
    ally_id: CombatantID,
    goblin_id: CombatantID,
    ogre_id: CombatantID,
}

impl Clearing {
    fn start(edition: Edition) -> Clearing {
        let mut battle: Battle = Battle::new(
            edition.create_ruleset(),
            Box::new(GridBattlefield::new(GRID_COLUMNS, GRID_ROWS)),
            DiceRoller::preset(vec![20, 1, 1, 1]),
        );
        let scout_id: CombatantID = battle
            .add_combatant(
                SideID::new(HEROES),
                StatBlockBuilder::new("Scout")
                    .speed(SCOUT_SPEED_IN_FEET)
                    .build(),
                cell(0, 0),
            )
            .unwrap();
        let ally_id: CombatantID = battle
            .add_combatant(
                SideID::new(HEROES),
                StatBlockBuilder::new("Ally").build(),
                cell(2, 0),
            )
            .unwrap();
        let goblin_id: CombatantID = battle
            .add_combatant(
                SideID::new(MONSTERS),
                StatBlockBuilder::new("Goblin")
                    .hit_points(GOBLIN_MAXIMUM_HIT_POINTS)
                    .attack_range(AttackRange::Ranged {
                        normal_range_in_feet: 80,
                        long_range_in_feet: 320,
                    })
                    .makes_death_saving_throws()
                    .build(),
                cell(0, 2),
            )
            .unwrap();
        let ogre_id: CombatantID = battle
            .add_combatant(
                SideID::new(MONSTERS),
                StatBlockBuilder::new("Ogre").hit_points(50).build(),
                cell(10, 10),
            )
            .unwrap();
        battle.start().unwrap();

        Clearing {
            battle,
            scout_id,
            ally_id,
            goblin_id,
            ogre_id,
        }
    }

    fn move_scout(&mut self, waypoints: Vec<Position>) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::Move {
            combatant_id: self.scout_id,
            waypoints,
        })
    }

    fn deal_damage_to_goblin(&mut self, amount: u32) {
        self.battle
            .submit_dungeon_master_command(DungeonMasterCommand::DealDamage {
                combatant_id: self.goblin_id,
                amount,
                damage_type: DamageType::Piercing,
            })
            .unwrap();
    }

    fn end_turn(&mut self, combatant_id: CombatantID) {
        self.battle
            .submit(Intent::EndTurn { combatant_id })
            .unwrap();
    }

    fn position_of(&self, combatant_id: CombatantID) -> Position {
        self.battle.combatant(combatant_id).unwrap().position()
    }

    fn scout_remaining_movement(&self) -> u32 {
        self.battle.active_turns()[0].remaining_movement_in_feet()
    }
}

#[test]
fn a_turn_starts_with_movement_equal_to_speed() {
    let clearing: Clearing = Clearing::start(Edition::Srd52);

    assert_eq!(clearing.scout_remaining_movement(), SCOUT_SPEED_IN_FEET);
}

#[test]
fn moving_spends_movement_and_records_every_step() {
    let mut clearing: Clearing = Clearing::start(Edition::Srd52);

    let events: Vec<BattleEvent> = clearing.move_scout(vec![cell(1, 3)]).unwrap();

    assert_eq!(
        events,
        vec![BattleEvent::CombatantMoved {
            combatant_id: clearing.scout_id,
            path: vec![cell(0, 1), cell(1, 2), cell(1, 3)],
            destination: cell(1, 3),
            movement_cost_in_feet: 15,
            remaining_movement_in_feet: 15,
        }]
    );
    assert_eq!(clearing.position_of(clearing.scout_id), cell(1, 3));
    assert_eq!(clearing.scout_remaining_movement(), 15);
}

#[test]
fn diagonal_squares_cost_five_feet_like_any_other() {
    let mut clearing: Clearing = Clearing::start(Edition::Srd52);

    clearing.move_scout(vec![cell(4, 4)]).unwrap();

    assert_eq!(clearing.scout_remaining_movement(), 10);
}

#[test]
fn movement_can_be_split_into_several_moves() {
    let mut clearing: Clearing = Clearing::start(Edition::Srd52);

    clearing.move_scout(vec![cell(0, 1)]).unwrap();
    clearing.move_scout(vec![cell(5, 1)]).unwrap();

    assert_eq!(clearing.scout_remaining_movement(), 0);
    assert_eq!(
        clearing.move_scout(vec![cell(6, 1)]),
        Err(RuleViolation::NotEnoughMovement {
            combatant_id: clearing.scout_id,
            movement_cost_in_feet: 5,
            remaining_movement_in_feet: 0
        })
    );
}

#[test]
fn moving_further_than_the_remaining_movement_records_nothing() {
    let mut clearing: Clearing = Clearing::start(Edition::Srd52);
    let event_count_before_move: usize = clearing.battle.event_log().len();

    assert_eq!(
        clearing.move_scout(vec![cell(7, 7)]),
        Err(RuleViolation::NotEnoughMovement {
            combatant_id: clearing.scout_id,
            movement_cost_in_feet: 35,
            remaining_movement_in_feet: SCOUT_SPEED_IN_FEET
        })
    );
    assert_eq!(clearing.battle.event_log().len(), event_count_before_move);
    assert_eq!(clearing.position_of(clearing.scout_id), cell(0, 0));
}

#[test]
fn waypoints_let_a_path_go_around_a_creature() {
    let mut clearing: Clearing = Clearing::start(Edition::Srd52);

    clearing
        .move_scout(vec![cell(1, 1), cell(1, 3), cell(0, 4)])
        .unwrap();

    assert_eq!(clearing.position_of(clearing.scout_id), cell(0, 4));
    assert_eq!(clearing.scout_remaining_movement(), 10);
}

#[test]
fn dashing_adds_speed_to_the_movement_and_uses_the_action() {
    let mut clearing: Clearing = Clearing::start(Edition::Srd52);

    let events: Vec<BattleEvent> = clearing
        .battle
        .submit(Intent::Dash {
            combatant_id: clearing.scout_id,
            action_cost: ActionCost::Action,
        })
        .unwrap();

    assert_eq!(
        events,
        vec![
            BattleEvent::ActionUsed {
                combatant_id: clearing.scout_id
            },
            BattleEvent::Dashed {
                combatant_id: clearing.scout_id,
                extra_movement_in_feet: SCOUT_SPEED_IN_FEET,
                remaining_movement_in_feet: SCOUT_SPEED_IN_FEET * 2
            }
        ]
    );
    clearing.move_scout(vec![cell(12, 6)]).unwrap();
    assert_eq!(
        clearing.battle.submit(Intent::Dash {
            combatant_id: clearing.scout_id,
            action_cost: ActionCost::Action
        }),
        Err(RuleViolation::ActionAlreadyUsed {
            combatant_id: clearing.scout_id
        })
    );
}

#[test]
fn movement_is_restored_at_the_start_of_each_turn() {
    let mut clearing: Clearing = Clearing::start(Edition::Srd52);
    clearing.move_scout(vec![cell(6, 6)]).unwrap();

    clearing.end_turn(clearing.scout_id);
    clearing.end_turn(clearing.ally_id);
    clearing.end_turn(clearing.goblin_id);
    clearing.end_turn(clearing.ogre_id);

    assert_eq!(clearing.battle.round(), 2);
    assert_eq!(clearing.scout_remaining_movement(), SCOUT_SPEED_IN_FEET);
}

#[test]
fn only_the_combatant_whose_turn_it_is_can_move() {
    let mut clearing: Clearing = Clearing::start(Edition::Srd52);

    assert_eq!(
        clearing.battle.submit(Intent::Move {
            combatant_id: clearing.ally_id,
            waypoints: vec![cell(3, 0)]
        }),
        Err(RuleViolation::NotThisCombatantsTurn {
            combatant_id: clearing.ally_id
        })
    );
}

#[test]
fn a_move_cannot_end_in_another_creatures_space() {
    let mut clearing: Clearing = Clearing::start(Edition::Srd52);

    assert_eq!(
        clearing.move_scout(vec![cell(2, 0)]),
        Err(RuleViolation::SpaceIsOccupied {
            position: cell(2, 0),
            occupant_id: clearing.ally_id
        })
    );
}

#[test]
fn in_2014_rules_moving_through_an_allys_space_costs_extra_movement() {
    let mut clearing: Clearing = Clearing::start(Edition::Srd51);

    clearing.move_scout(vec![cell(4, 0)]).unwrap();

    assert_eq!(clearing.position_of(clearing.scout_id), cell(4, 0));
    assert_eq!(clearing.scout_remaining_movement(), 30 - 20 - 5);
}

#[test]
fn in_2024_rules_moving_through_an_allys_space_costs_nothing_extra() {
    let mut clearing: Clearing = Clearing::start(Edition::Srd52);

    clearing.move_scout(vec![cell(4, 0)]).unwrap();

    assert_eq!(clearing.position_of(clearing.scout_id), cell(4, 0));
    assert_eq!(clearing.scout_remaining_movement(), 30 - 20);
}

#[test]
fn a_conscious_enemy_blocks_the_way() {
    let mut clearing: Clearing = Clearing::start(Edition::Srd52);

    assert_eq!(
        clearing.move_scout(vec![cell(0, 4)]),
        Err(RuleViolation::MovementBlocked {
            blocker_id: clearing.goblin_id,
            position: cell(0, 2)
        })
    );
}

#[test]
fn in_2024_rules_an_incapacitated_enemy_can_be_moved_through() {
    let mut clearing: Clearing = Clearing::start(Edition::Srd52);
    clearing.deal_damage_to_goblin(GOBLIN_MAXIMUM_HIT_POINTS);
    assert!(matches!(
        clearing
            .battle
            .combatant(clearing.goblin_id)
            .unwrap()
            .life_state(),
        LifeState::Dying { .. }
    ));

    clearing.move_scout(vec![cell(0, 4)]).unwrap();

    assert_eq!(clearing.scout_remaining_movement(), 30 - 20 - 5);
}

#[test]
fn in_2014_rules_an_incapacitated_enemy_still_blocks_the_way() {
    let mut clearing: Clearing = Clearing::start(Edition::Srd51);
    clearing.deal_damage_to_goblin(GOBLIN_MAXIMUM_HIT_POINTS);

    assert_eq!(
        clearing.move_scout(vec![cell(0, 4)]),
        Err(RuleViolation::MovementBlocked {
            blocker_id: clearing.goblin_id,
            position: cell(0, 2)
        })
    );
}

#[test]
fn the_dead_leave_their_space_free() {
    let mut clearing: Clearing = Clearing::start(Edition::Srd51);
    clearing.deal_damage_to_goblin(GOBLIN_MAXIMUM_HIT_POINTS * 2);
    assert_eq!(
        clearing
            .battle
            .combatant(clearing.goblin_id)
            .unwrap()
            .life_state(),
        LifeState::Dead
    );

    clearing.move_scout(vec![cell(0, 2)]).unwrap();

    assert_eq!(clearing.scout_remaining_movement(), 20);
}

#[test]
fn a_path_must_go_somewhere() {
    let mut clearing: Clearing = Clearing::start(Edition::Srd52);

    assert_eq!(
        clearing.move_scout(vec![]),
        Err(RuleViolation::PathGoesNowhere {
            combatant_id: clearing.scout_id
        })
    );
    assert_eq!(
        clearing.move_scout(vec![cell(0, 0)]),
        Err(RuleViolation::PathGoesNowhere {
            combatant_id: clearing.scout_id
        })
    );
}

#[test]
fn every_waypoint_must_be_a_valid_position() {
    let mut clearing: Clearing = Clearing::start(Edition::Srd52);

    assert_eq!(
        clearing.move_scout(vec![Position::new(3, 0)]),
        Err(RuleViolation::InvalidPosition(PositionError::NotOnGrid {
            position: Position::new(3, 0)
        }))
    );
    assert_eq!(
        clearing.move_scout(vec![cell(1, 0), cell(GRID_COLUMNS, 0)]),
        Err(RuleViolation::InvalidPosition(
            PositionError::OutsideBattlefield {
                position: cell(GRID_COLUMNS, 0)
            }
        ))
    );
}

#[test]
fn the_dungeon_master_can_place_a_combatant_on_any_free_space() {
    let mut clearing: Clearing = Clearing::start(Edition::Srd52);

    clearing
        .battle
        .submit_dungeon_master_command(DungeonMasterCommand::PlaceCombatant {
            combatant_id: clearing.ogre_id,
            position: cell(1, 0),
        })
        .unwrap();

    assert_eq!(clearing.position_of(clearing.ogre_id), cell(1, 0));
    assert_eq!(
        clearing
            .battle
            .submit_dungeon_master_command(DungeonMasterCommand::PlaceCombatant {
                combatant_id: clearing.ogre_id,
                position: cell(2, 0),
            }),
        Err(RuleViolation::SpaceIsOccupied {
            position: cell(2, 0),
            occupant_id: clearing.ally_id
        })
    );
}

#[test]
fn combatants_cannot_join_on_top_of_each_other() {
    let mut battle: Battle = Battle::new(
        Edition::Srd52.create_ruleset(),
        Box::new(GridBattlefield::new(GRID_COLUMNS, GRID_ROWS)),
        DiceRoller::preset(vec![]),
    );
    let ana_id: CombatantID = battle
        .add_combatant(
            SideID::new(HEROES),
            StatBlockBuilder::new("Ana").build(),
            cell(3, 3),
        )
        .unwrap();

    assert_eq!(
        battle.add_combatant(
            SideID::new(MONSTERS),
            StatBlockBuilder::new("Bo").build(),
            cell(3, 3)
        ),
        Err(RuleViolation::SpaceIsOccupied {
            position: cell(3, 3),
            occupant_id: ana_id
        })
    );
}

#[test]
fn on_a_sketch_distances_are_straight_lines_and_creatures_still_block() {
    let mut battle: Battle = Battle::new(
        Edition::Srd52.create_ruleset(),
        Box::new(SketchBattlefield::new(100, 100)),
        DiceRoller::preset(vec![20, 1, 1]),
    );
    let scout_id: CombatantID = battle
        .add_combatant(
            SideID::new(HEROES),
            StatBlockBuilder::new("Scout").build(),
            Position::new(0, 0),
        )
        .unwrap();
    let goblin_id: CombatantID = battle
        .add_combatant(
            SideID::new(MONSTERS),
            StatBlockBuilder::new("Goblin").build(),
            Position::new(0, 12),
        )
        .unwrap();
    battle
        .add_combatant(
            SideID::new(MONSTERS),
            StatBlockBuilder::new("Ogre").build(),
            Position::new(90, 90),
        )
        .unwrap();
    battle.start().unwrap();

    assert_eq!(
        battle.submit(Intent::Move {
            combatant_id: scout_id,
            waypoints: vec![Position::new(0, 24)],
        }),
        Err(RuleViolation::MovementBlocked {
            blocker_id: goblin_id,
            position: Position::new(0, 10)
        })
    );

    battle
        .submit(Intent::Move {
            combatant_id: scout_id,
            waypoints: vec![Position::new(18, 24)],
        })
        .unwrap();

    assert_eq!(
        battle.combatant(scout_id).unwrap().position(),
        Position::new(18, 24)
    );
    assert_eq!(battle.active_turns()[0].remaining_movement_in_feet(), 0);
}
