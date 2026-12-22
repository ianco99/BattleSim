mod event_printer;
mod skirmish_director;
mod skirmish_settings;

use std::env;
use std::path::Path;

use content::ContentLibrary;
use content::monsters::MonsterDefinition;
use event_printer::EventPrinter;
use rules::attacks::{
    AttackBonus, AttackDefinition, AttackRange, DamageAffinities, DamageType, Multiattack,
};
use rules::battlefields::GridBattlefield;
use rules::combat::Battle;
use rules::combatants::{Ability, AbilityScores, CreatureSize, CreatureType, SideID, StatBlock};
use rules::dice::{DiceExpression, DiceRoller};
use rules::effects::Effect;
use skirmish_director::SkirmishDirector;
use skirmish_settings::SkirmishSettings;

const CONTENT_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content");
const HEROES: u32 = 0;
const MONSTERS: u32 = 1;
const GRID_COLUMNS: u32 = 14;
const GRID_ROWS: u32 = 12;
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

    battle
        .add_combatant(
            SideID::new(HEROES),
            StatBlock {
                name: String::from("Ser Aldric"),
                size: CreatureSize::Medium,
                creature_type: CreatureType::Humanoid,
                ability_scores: AbilityScores {
                    strength: 16,
                    dexterity: 12,
                    constitution: 14,
                    intelligence: 10,
                    wisdom: 11,
                    charisma: 13,
                },
                proficiency_bonus: 2,
                saving_throw_proficiencies: vec![Ability::Strength, Ability::Constitution],
                skill_proficiencies: Vec::new(),
                armor_class: 18,
                maximum_hit_points: 22,
                speed_in_feet: 30,
                damage_affinities: DamageAffinities::default(),
                condition_immunities: Vec::new(),
                is_immune_to_exhaustion: false,
                can_make_death_saving_throws: true,
                traits: Vec::new(),
                bonus_action_options: Vec::new(),
                attacks: vec![AttackDefinition {
                    name: String::from("Longsword"),
                    range: AttackRange::Melee { reach_in_feet: 5 },
                    attack_bonus: AttackBonus::Calculated {
                        ability: Ability::Strength,
                        is_proficient: true,
                        extra_bonus: 0,
                    },
                    recharge: None,
                    hit_effects: vec![Effect::Damage {
                        dice: DiceExpression::parse("1d8+3").expect("valid dice expression"),
                        damage_type: DamageType::Slashing,
                    }],
                }],
                multiattack: Multiattack::default(),
                special_actions: Vec::new(),
            },
            GridBattlefield::position_of_cell(0, 2),
        )
        .expect("a battle in setup accepts combatants");

    battle
        .add_combatant(
            SideID::new(HEROES),
            StatBlock {
                name: String::from("Brannoc"),
                size: CreatureSize::Medium,
                creature_type: CreatureType::Humanoid,
                ability_scores: AbilityScores {
                    strength: 14,
                    dexterity: 10,
                    constitution: 14,
                    intelligence: 10,
                    wisdom: 15,
                    charisma: 12,
                },
                proficiency_bonus: 2,
                saving_throw_proficiencies: vec![Ability::Wisdom, Ability::Charisma],
                skill_proficiencies: Vec::new(),
                armor_class: 16,
                maximum_hit_points: 20,
                speed_in_feet: 25,
                damage_affinities: DamageAffinities::default(),
                condition_immunities: Vec::new(),
                is_immune_to_exhaustion: false,
                can_make_death_saving_throws: true,
                traits: Vec::new(),
                bonus_action_options: Vec::new(),
                attacks: vec![AttackDefinition {
                    name: String::from("Warhammer"),
                    range: AttackRange::Melee { reach_in_feet: 5 },
                    attack_bonus: AttackBonus::Calculated {
                        ability: Ability::Strength,
                        is_proficient: true,
                        extra_bonus: 0,
                    },
                    recharge: None,
                    hit_effects: vec![Effect::Damage {
                        dice: DiceExpression::parse("1d8+2").expect("valid dice expression"),
                        damage_type: DamageType::Bludgeoning,
                    }],
                }],
                multiattack: Multiattack::default(),
                special_actions: Vec::new(),
            },
            GridBattlefield::position_of_cell(0, 4),
        )
        .expect("a battle in setup accepts combatants");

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
