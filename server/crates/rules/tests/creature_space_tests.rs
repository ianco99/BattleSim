mod fixtures;

use fixtures::{Showdown, SpellBuilder, StatBlockBuilder};
use rules::actions::ActionAim;
use rules::battlefields::{
    Battlefield, GridBattlefield, OccupiedSpace, Position, SketchBattlefield,
};
use rules::combat::{Battle, BattleEvent, DungeonMasterCommand, Intent, RuleViolation};
use rules::combatants::{CombatantID, CreatureSize, SideID, StatBlock};
use rules::dice::DiceRoller;
use rules::rulesets::Edition;

const HEROES: u32 = 0;
const MONSTERS: u32 = 1;

fn cell(column: u32, row: u32) -> Position {
    GridBattlefield::position_of_cell(column, row)
}

fn creature_of(size: CreatureSize) -> StatBlock {
    StatBlockBuilder::new("Creature").size(size).build()
}

struct Meeting {
    battle: Battle,
    hero_id: CombatantID,
    monster_id: CombatantID,
}

impl Meeting {
    fn between(
        edition: Edition,
        hero_size: CreatureSize,
        hero_position: Position,
        monster_size: CreatureSize,
        monster_position: Position,
    ) -> Meeting {
        let mut battle: Battle = Battle::new(
            edition.create_ruleset(),
            Box::new(GridBattlefield::new(20, 20)),
            DiceRoller::preset(vec![20, 1, 10, 4]),
        );
        let hero_id: CombatantID = battle
            .add_combatant(SideID::new(HEROES), creature_of(hero_size), hero_position)
            .unwrap();
        let monster_id: CombatantID = battle
            .add_combatant(
                SideID::new(MONSTERS),
                creature_of(monster_size),
                monster_position,
            )
            .unwrap();
        battle.start().unwrap();
        Meeting {
            battle,
            hero_id,
            monster_id,
        }
    }

    fn move_hero_to(&mut self, position: Position) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::Move {
            combatant_id: self.hero_id,
            waypoints: vec![position],
        })
    }
}

#[test]
fn a_grid_measures_between_the_nearest_squares_of_two_spaces() {
    let grid: GridBattlefield = GridBattlefield::new(20, 20);
    let ogre_space: OccupiedSpace = CreatureSize::Large.space_at(cell(5, 5));

    for (position, expected_distance_in_feet) in [
        (cell(4, 5), 5),
        (cell(5, 5), 0),
        (cell(6, 6), 0),
        (cell(7, 6), 5),
        (cell(7, 7), 5),
        (cell(8, 5), 10),
        (cell(6, 9), 15),
    ] {
        let hero_space: OccupiedSpace = CreatureSize::Medium.space_at(position);
        assert_eq!(
            grid.distance_between_spaces(ogre_space, hero_space),
            expected_distance_in_feet,
            "{position}"
        );
        assert_eq!(
            grid.distance_between_spaces(hero_space, ogre_space),
            expected_distance_in_feet,
            "{position}"
        );
    }
}

#[test]
fn a_sketch_measures_between_the_edges_of_round_spaces() {
    let sketch: SketchBattlefield = SketchBattlefield::new(200, 200);
    let dragon_space: OccupiedSpace = CreatureSize::Gargantuan.space_at(Position::new(100, 100));

    let next_to_it: OccupiedSpace = CreatureSize::Medium.space_at(Position::new(112, 100));
    let inside_it: OccupiedSpace = CreatureSize::Medium.space_at(Position::new(109, 100));

    assert_eq!(sketch.distance_between_spaces(dragon_space, next_to_it), 5);
    assert!(!sketch.is_overlapping(dragon_space, next_to_it));
    assert!(sketch.is_overlapping(dragon_space, inside_it));
}

#[test]
fn every_position_next_to_a_space_touches_it_without_overlapping() {
    let grid: GridBattlefield = GridBattlefield::new(30, 30);
    let sketch: SketchBattlefield = SketchBattlefield::new(150, 150);
    let battlefields: [&dyn Battlefield; 2] = [&grid, &sketch];
    let sizes: [CreatureSize; 4] = [
        CreatureSize::Medium,
        CreatureSize::Large,
        CreatureSize::Huge,
        CreatureSize::Gargantuan,
    ];

    for battlefield in battlefields {
        for size in sizes {
            for newcomer_size in sizes {
                let space: OccupiedSpace = size.space_at(Position::new(60, 60));
                let positions: Vec<Position> =
                    battlefield.positions_next_to(space, newcomer_size.space_side_in_feet());
                assert!(positions.len() >= 8);
                for position in positions {
                    let newcomer_space: OccupiedSpace = newcomer_size.space_at(position);
                    assert!(
                        !battlefield.is_overlapping(space, newcomer_space),
                        "{position}"
                    );
                }
                let nearest_distance_in_feet: Option<u32> = battlefield
                    .positions_next_to(space, newcomer_size.space_side_in_feet())
                    .into_iter()
                    .map(|position: Position| {
                        battlefield.distance_between_spaces(space, newcomer_size.space_at(position))
                    })
                    .min();
                assert_eq!(nearest_distance_in_feet, Some(5));
            }
        }
    }
}

#[test]
fn a_large_creature_needs_its_whole_space_inside_and_free() {
    let meeting: Meeting = Meeting::between(
        Edition::Srd51,
        CreatureSize::Medium,
        cell(5, 5),
        CreatureSize::Large,
        cell(10, 10),
    );
    let mut battle: Battle = meeting.battle;

    for (position, is_free) in [
        (cell(18, 18), true),
        (cell(19, 18), false),
        (cell(4, 4), false),
        (cell(5, 5), false),
        (cell(6, 5), true),
        (cell(3, 5), true),
    ] {
        let result: Result<Vec<BattleEvent>, RuleViolation> =
            battle.submit_dungeon_master_command(DungeonMasterCommand::PlaceCombatant {
                combatant_id: meeting.monster_id,
                position,
            });
        assert_eq!(result.is_ok(), is_free, "{position}");
    }
}

#[test]
fn a_large_creature_can_be_hit_from_every_side() {
    for (position, is_in_reach) in [
        (cell(9, 9), true),
        (cell(12, 12), true),
        (cell(12, 10), true),
        (cell(13, 10), false),
        (cell(8, 10), false),
    ] {
        let mut meeting: Meeting = Meeting::between(
            Edition::Srd51,
            CreatureSize::Medium,
            position,
            CreatureSize::Large,
            cell(10, 10),
        );
        let result: Result<Vec<BattleEvent>, RuleViolation> =
            meeting.battle.submit(Intent::Attack {
                attacker_id: meeting.hero_id,
                target_id: meeting.monster_id,
                attack_index: 0,
            });
        assert_eq!(result.is_ok(), is_in_reach, "{position}");
    }
}

#[test]
fn a_creature_can_move_through_an_enemy_two_sizes_apart() {
    for (monster_size, can_pass) in [
        (CreatureSize::Medium, false),
        (CreatureSize::Large, false),
        (CreatureSize::Huge, true),
    ] {
        let mut meeting: Meeting = Meeting::between(
            Edition::Srd51,
            CreatureSize::Medium,
            cell(4, 5),
            monster_size,
            cell(5, 5),
        );
        let planned_move = meeting
            .battle
            .plan_move(meeting.hero_id, &[cell(5, 5), cell(5, 4)]);
        assert_eq!(planned_move.is_ok(), can_pass, "{monster_size:?}");
        assert!(meeting.move_hero_to(cell(5, 5)).is_err());
    }
}

#[test]
fn only_the_2024_rules_ignore_tiny_creatures_while_moving() {
    for (edition, monster_size, expected_cost_in_feet) in [
        (Edition::Srd51, CreatureSize::Tiny, Some(15)),
        (Edition::Srd52, CreatureSize::Tiny, Some(10)),
        (Edition::Srd52, CreatureSize::Small, None),
    ] {
        let meeting: Meeting = Meeting::between(
            edition,
            CreatureSize::Medium,
            cell(4, 5),
            monster_size,
            cell(5, 5),
        );
        let cost_in_feet: Option<u32> = meeting
            .battle
            .plan_move(meeting.hero_id, &[cell(6, 5)])
            .ok()
            .map(|planned_move| planned_move.movement_cost_in_feet());
        assert_eq!(
            cost_in_feet, expected_cost_in_feet,
            "{edition:?} {monster_size:?}"
        );
    }
}

#[test]
fn leaving_the_reach_of_a_large_creature_counts_from_its_edge() {
    let mut meeting: Meeting = Meeting::between(
        Edition::Srd51,
        CreatureSize::Medium,
        cell(12, 11),
        CreatureSize::Large,
        cell(10, 10),
    );

    meeting.move_hero_to(cell(12, 12)).unwrap();
    assert!(meeting.battle.interrupted_move().is_none());
    meeting.move_hero_to(cell(13, 13)).unwrap();
    assert!(meeting.battle.interrupted_move().is_some());
}

#[test]
fn an_area_reaches_a_large_creature_through_any_of_its_squares() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd51,
        Showdown::caster_with(vec![SpellBuilder::fireball().build()], 5),
        vec![
            (
                Showdown::ENEMY_SIDE,
                creature_of(CreatureSize::Huge),
                cell(20, 20),
            ),
            (
                Showdown::ENEMY_SIDE,
                creature_of(CreatureSize::Medium),
                cell(20, 23),
            ),
            (
                Showdown::ENEMY_SIDE,
                creature_of(CreatureSize::Medium),
                cell(15, 20),
            ),
        ],
        &[1, 1, 1, 1, 1, 1, 1, 1, 2, 2],
    );

    showdown
        .cast(
            Showdown::FIRST_SPELL,
            3,
            ActionAim::Point {
                center: Position::new(130, 105),
            },
        )
        .unwrap();

    let damage_amounts: Vec<(CombatantID, u32)> =
        Showdown::damage_amounts_in(showdown.battle.event_log());
    assert_eq!(damage_amounts.len(), 1);
    assert_eq!(damage_amounts[0].0, showdown.other_ids[0]);
}

#[test]
fn a_push_from_a_large_creature_goes_straight_away_from_its_side() {
    let grid: GridBattlefield = GridBattlefield::new(20, 20);
    let ogre_space: OccupiedSpace = CreatureSize::Large.space_at(cell(5, 5));

    for (position, expected_position) in [
        (cell(7, 6), cell(8, 6)),
        (cell(6, 4), cell(6, 3)),
        (cell(7, 7), cell(8, 8)),
        (cell(4, 5), cell(3, 5)),
    ] {
        assert_eq!(
            grid.step_away_from(ogre_space, CreatureSize::Medium.space_at(position)),
            expected_position,
        );
    }
}

#[test]
fn a_push_in_a_sketch_follows_the_line_between_the_creatures() {
    let sketch: SketchBattlefield = SketchBattlefield::new(200, 200);
    let origin: OccupiedSpace = CreatureSize::Medium.space_at(Position::new(100, 100));

    for (position, expected_position) in [
        (Position::new(103, 104), Position::new(106, 108)),
        (Position::new(95, 100), Position::new(90, 100)),
        (Position::new(100, 100), Position::new(100, 100)),
    ] {
        assert_eq!(
            sketch.step_away_from(origin, CreatureSize::Medium.space_at(position)),
            expected_position,
        );
    }
}
