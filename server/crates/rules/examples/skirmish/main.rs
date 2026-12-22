mod event_printer;
mod skirmish_director;

use std::env;

use event_printer::EventPrinter;
use rules::actions::BasicAction;
use rules::attacks::{AttackBonus, AttackDefinition, AttackRange, DamageType};
use rules::battlefields::GridBattlefield;
use rules::combat::{Battle, DungeonMasterCommand, TurnSlot};
use rules::combatants::{Ability, AbilityScores, CombatantID, SideID, Skill, StatBlock};
use rules::dice::{DiceExpression, DiceRoller};
use rules::rulesets::Edition;
use skirmish_director::SkirmishDirector;

const DEFAULT_SEED: u64 = 16;
const SEED_ARGUMENT: &str = "--seed";
const HEROES: u32 = 0;
const MONSTERS: u32 = 1;
const GRID_COLUMNS: u32 = 14;
const GRID_ROWS: u32 = 7;

fn main() {
    let mut seed: u64 = DEFAULT_SEED;
    let mut is_next_argument_the_seed: bool = false;
    for argument in env::args() {
        if is_next_argument_the_seed {
            seed = argument
                .parse::<u64>()
                .expect("--seed takes a whole number");
            is_next_argument_the_seed = false;
        } else if argument == SEED_ARGUMENT {
            is_next_argument_the_seed = true;
        }
    }

    let mut battle: Battle = Battle::new(
        Edition::Srd52.create_ruleset(),
        Box::new(GridBattlefield::new(GRID_COLUMNS, GRID_ROWS)),
        DiceRoller::seeded(seed),
    );
    let mut event_printer: EventPrinter = EventPrinter::new();
    println!(
        "Skirmish with seed {seed} using {} on a {GRID_COLUMNS} by {GRID_ROWS} grid",
        battle.ruleset().edition()
    );
    println!();

    let aldric_id: CombatantID = battle
        .add_combatant(
            SideID::new(HEROES),
            StatBlock {
                name: String::from("Ser Aldric"),
                ability_scores: AbilityScores {
                    strength: 16,
                    dexterity: 12,
                    constitution: 14,
                    intelligence: 10,
                    wisdom: 11,
                    charisma: 13,
                },
                proficiency_bonus: 2,
                skill_proficiencies: Vec::new(),
                armor_class: 18,
                maximum_hit_points: 22,
                speed_in_feet: 30,
                can_make_death_saving_throws: true,
                bonus_action_options: Vec::new(),
                attacks: vec![AttackDefinition {
                    name: String::from("Longsword"),
                    range: AttackRange::Melee { reach_in_feet: 5 },
                    attack_bonus: AttackBonus::Calculated {
                        ability: Ability::Strength,
                        is_proficient: true,
                        extra_bonus: 0,
                    },
                    damage: DiceExpression::parse("1d8+3").expect("valid dice expression"),
                    damage_type: DamageType::Slashing,
                }],
            },
            GridBattlefield::position_of_cell(0, 2),
        )
        .expect("a battle in setup accepts combatants");

    let brannoc_id: CombatantID = battle
        .add_combatant(
            SideID::new(HEROES),
            StatBlock {
                name: String::from("Brannoc"),
                ability_scores: AbilityScores {
                    strength: 14,
                    dexterity: 10,
                    constitution: 14,
                    intelligence: 10,
                    wisdom: 15,
                    charisma: 12,
                },
                proficiency_bonus: 2,
                skill_proficiencies: Vec::new(),
                armor_class: 16,
                maximum_hit_points: 20,
                speed_in_feet: 25,
                can_make_death_saving_throws: true,
                bonus_action_options: Vec::new(),
                attacks: vec![AttackDefinition {
                    name: String::from("Warhammer"),
                    range: AttackRange::Melee { reach_in_feet: 5 },
                    attack_bonus: AttackBonus::Calculated {
                        ability: Ability::Strength,
                        is_proficient: true,
                        extra_bonus: 0,
                    },
                    damage: DiceExpression::parse("1d8+2").expect("valid dice expression"),
                    damage_type: DamageType::Bludgeoning,
                }],
            },
            GridBattlefield::position_of_cell(0, 4),
        )
        .expect("a battle in setup accepts combatants");

    battle
        .add_combatant(
            SideID::new(MONSTERS),
            StatBlock {
                name: String::from("Grukk the Brute"),
                ability_scores: AbilityScores {
                    strength: 18,
                    dexterity: 10,
                    constitution: 16,
                    intelligence: 7,
                    wisdom: 9,
                    charisma: 8,
                },
                proficiency_bonus: 2,
                skill_proficiencies: Vec::new(),
                armor_class: 13,
                maximum_hit_points: 34,
                speed_in_feet: 30,
                can_make_death_saving_throws: false,
                bonus_action_options: Vec::new(),
                attacks: vec![AttackDefinition {
                    name: String::from("Greataxe"),
                    range: AttackRange::Melee { reach_in_feet: 5 },
                    attack_bonus: AttackBonus::Set { value: 6 },
                    damage: DiceExpression::parse("1d12+4").expect("valid dice expression"),
                    damage_type: DamageType::Slashing,
                }],
            },
            GridBattlefield::position_of_cell(11, 2),
        )
        .expect("a battle in setup accepts combatants");

    battle
        .add_combatant(
            SideID::new(MONSTERS),
            StatBlock {
                name: String::from("Snik the Goblin"),
                ability_scores: AbilityScores {
                    strength: 8,
                    dexterity: 14,
                    constitution: 10,
                    intelligence: 10,
                    wisdom: 8,
                    charisma: 8,
                },
                proficiency_bonus: 2,
                skill_proficiencies: vec![Skill::Stealth],
                armor_class: 15,
                maximum_hit_points: 7,
                speed_in_feet: 30,
                can_make_death_saving_throws: false,
                bonus_action_options: vec![BasicAction::Disengage, BasicAction::Hide],
                attacks: vec![AttackDefinition {
                    name: String::from("Shortbow"),
                    range: AttackRange::Ranged {
                        normal_range_in_feet: 80,
                        long_range_in_feet: 320,
                    },
                    attack_bonus: AttackBonus::Set { value: 4 },
                    damage: DiceExpression::parse("1d6+2").expect("valid dice expression"),
                    damage_type: DamageType::Piercing,
                }],
            },
            GridBattlefield::position_of_cell(13, 5),
        )
        .expect("a battle in setup accepts combatants");

    battle.start().expect("both sides are present");
    event_printer.print_new_events(&battle);

    let mut turn_order_with_heroes_together: Vec<TurnSlot> = Vec::new();
    let mut has_placed_heroes: bool = false;
    for turn_slot in battle.turn_order() {
        let is_hero_slot: bool = turn_slot.contains(aldric_id) || turn_slot.contains(brannoc_id);
        if !is_hero_slot {
            turn_order_with_heroes_together.push(turn_slot.clone());
        } else if !has_placed_heroes {
            turn_order_with_heroes_together.push(TurnSlot::new(vec![aldric_id, brannoc_id]));
            has_placed_heroes = true;
        }
    }

    println!();
    println!("The DM lets the heroes act together");
    battle
        .submit_dungeon_master_command(DungeonMasterCommand::SetTurnOrder {
            turn_order: turn_order_with_heroes_together,
        })
        .expect("every combatant is listed once");
    event_printer.print_new_events(&battle);

    SkirmishDirector::new(battle, event_printer).run();
}
