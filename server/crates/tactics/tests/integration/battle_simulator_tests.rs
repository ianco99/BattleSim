use std::path::Path;
use std::time::{Duration, Instant};

use content::ContentLibrary;
use rules::battlefields::GridBattlefield;
use rules::combat::{Battle, BattleEvent};
use rules::combatants::SideID;
use rules::dice::DiceRoller;
use rules::rulesets::Edition;
use tactics::simulation::{BattleSimulator, BattleSource, SimulationReport};

const CONTENT_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content");
const LONG_ENOUGH: Duration = Duration::from_secs(600);

struct Encounter {
    events: Vec<BattleEvent>,
}

impl Encounter {
    fn between(first_monster_ids: &[&str], second_monster_ids: &[&str]) -> Encounter {
        let library: ContentLibrary =
            ContentLibrary::load(Edition::Srd52, Path::new(CONTENT_FOLDER)).unwrap();
        let mut battle: Battle =
            Encounter { events: Vec::new() }.create_battle(DiceRoller::seeded(0));
        for (side, monster_ids) in [(0, first_monster_ids), (1, second_monster_ids)] {
            for (row, monster_id) in (0..).zip(monster_ids) {
                battle
                    .add_combatant(
                        SideID::new(side),
                        library
                            .find_monster(monster_id)
                            .unwrap()
                            .create_stat_block(&library),
                        GridBattlefield::position_of_cell(4 + side * 5, row * 3),
                    )
                    .unwrap();
            }
        }
        Encounter {
            events: battle.event_log().to_vec(),
        }
    }

    fn simulate(&self, battle_count: u32) -> SimulationReport {
        BattleSimulator::new(battle_count, 11, Instant::now() + LONG_ENOUGH).run(self)
    }
}

impl BattleSource for Encounter {
    fn create_battle(&self, dice_roller: DiceRoller) -> Battle {
        Battle::replay(
            Edition::Srd52.create_ruleset(),
            Box::new(GridBattlefield::new(20, 20)),
            dice_roller,
            &self.events,
        )
    }
}

#[test]
fn every_battle_has_exactly_one_ending() {
    let report: SimulationReport =
        Encounter::between(&["wolf", "wolf"], &["skeleton", "skeleton"]).simulate(60);
    let win_count: u32 = report.win_count_by_side_id.values().sum();
    assert_eq!(report.battle_count, 60);
    assert_eq!(
        win_count + report.nobody_left_count + report.undecided_count + report.interrupted_count,
        60
    );
    assert_eq!(report.interrupted_count, 0);
    assert_eq!(report.tally_by_combatant_id.len(), 4);
    assert!(report.average_round_count() >= 1.0);
}

#[test]
fn the_same_seed_gives_the_same_report_on_any_number_of_threads() {
    let encounter: Encounter = Encounter::between(&["ogre"], &["wolf", "wolf", "wolf"]);
    let single_thread: rayon::ThreadPool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .unwrap();
    let many_threads: rayon::ThreadPool = rayon::ThreadPoolBuilder::new()
        .num_threads(8)
        .build()
        .unwrap();
    assert_eq!(
        single_thread.install(|| encounter.simulate(40)),
        many_threads.install(|| encounter.simulate(40))
    );
}

#[test]
fn a_far_stronger_side_almost_always_wins() {
    let report: SimulationReport =
        Encounter::between(&["fire-giant"], &["goblin-warrior"]).simulate(40);
    assert_eq!(report.win_count_by_side_id.get(&SideID::new(0)), Some(&40));
}

#[test]
fn equal_sides_win_about_as_often() {
    let report: SimulationReport =
        Encounter::between(&["wolf", "wolf"], &["wolf", "wolf"]).simulate(400);
    let win_count: u32 = report.win_count_by_side_id[&SideID::new(0)];
    assert!((140..=260).contains(&win_count), "{win_count} of 400");
}

#[test]
fn no_battle_starts_after_the_time_is_over() {
    let encounter: Encounter = Encounter::between(&["wolf"], &["wolf"]);
    let report: SimulationReport =
        BattleSimulator::new(100, 11, Instant::now() - Duration::from_secs(1)).run(&encounter);
    assert_eq!(report, SimulationReport::default());
}
