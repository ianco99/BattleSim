mod event_printer;
mod hero_roster;
mod skirmish_director;
mod skirmish_settings;
mod spell_advisor;
mod spell_purpose;

use std::env;
use std::path::Path;

use content::ContentLibrary;
use content::monsters::MonsterDefinition;
use event_printer::EventPrinter;
use hero_roster::HeroRoster;
use rules::battlefields::GridBattlefield;
use rules::combat::Battle;
use rules::combatants::SideID;
use rules::dice::DiceRoller;
use skirmish_director::SkirmishDirector;
use skirmish_settings::SkirmishSettings;

const CONTENT_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content");
const HEROES: u32 = 0;
const MONSTERS: u32 = 1;
const GRID_COLUMNS: u32 = 14;
const GRID_ROWS: u32 = 12;
const HERO_COLUMN: u32 = 0;
const FIRST_HERO_ROW: u32 = 2;
const ROWS_BETWEEN_HEROES: u32 = 2;
const MONSTER_COLUMN: u32 = 12;
const ROWS_BETWEEN_MONSTERS: u32 = 2;

fn main() {
    let arguments: Vec<String> = env::args().collect();
    let settings: SkirmishSettings = SkirmishSettings::from_arguments(&arguments);
    let library: ContentLibrary = ContentLibrary::load(settings.edition, Path::new(CONTENT_FOLDER))
        .expect("the content files are valid");

    let mut battle: Battle = Battle::new(
        settings.edition.create_ruleset(),
        Box::new(GridBattlefield::new(GRID_COLUMNS, GRID_ROWS)),
        DiceRoller::seeded(settings.seed),
    );
    let mut event_printer: EventPrinter = EventPrinter::new();
    println!(
        "Skirmish with seed {} using {}",
        settings.seed, settings.edition
    );
    println!();

    let hero_roster: HeroRoster = HeroRoster::new(&library);
    let mut hero_row: u32 = FIRST_HERO_ROW;
    for hero_id in &settings.hero_ids {
        battle
            .add_combatant(
                SideID::new(HEROES),
                hero_roster.create_hero(hero_id),
                GridBattlefield::position_of_cell(HERO_COLUMN, hero_row),
            )
            .expect("a battle in setup accepts combatants");
        hero_row += ROWS_BETWEEN_HEROES;
    }

    let mut monster_row: u32 = 0;
    for monster_id in &settings.monster_ids {
        let monster: &MonsterDefinition = match library.find_monster(monster_id) {
            Some(monster) => monster,
            None => panic!("{} has no monster called {monster_id}", library.edition()),
        };
        battle
            .add_combatant(
                SideID::new(MONSTERS),
                monster.create_stat_block(),
                GridBattlefield::position_of_cell(MONSTER_COLUMN, monster_row),
            )
            .expect("a battle in setup accepts combatants");
        monster_row += ROWS_BETWEEN_MONSTERS;
    }

    battle.start().expect("both sides are present");
    event_printer.print_new_events(&battle);
    SkirmishDirector::new(battle, event_printer).run();
}
