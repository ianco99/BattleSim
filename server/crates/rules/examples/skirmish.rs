use std::env;

use rules::attacks::{AttackBonus, AttackDefinition, DamageType};
use rules::combat::{Battle, BattleEvent, BattlePhase, DungeonMasterCommand, Intent, TurnSlot};
use rules::combatants::{Ability, AbilityScores, CombatantID, SideID, StatBlock};
use rules::dice::{DiceExpression, DiceRoller};
use rules::ruleset::Ruleset;

const DEFAULT_SEED: u64 = 7;
const SEED_ARGUMENT: &str = "--seed";
const HEROES: u32 = 0;
const MONSTERS: u32 = 1;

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

    let print_events = |battle: &Battle, events: &[BattleEvent]| {
        for event in events {
            match event {
                BattleEvent::ActionUsed { .. } => continue,
                BattleEvent::TurnSlotStarted { combatant_ids, .. } if combatant_ids.len() == 1 => {
                    continue;
                }
                BattleEvent::RoundStarted { .. } => println!(),
                _ => {}
            }
            println!("{}", event.describe(battle));
        }
    };

    let mut battle: Battle = Battle::new(Ruleset::Srd52, DiceRoller::seeded(seed));
    println!("Skirmish with seed {seed} using {}", battle.ruleset());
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
                armor_class: 18,
                maximum_hit_points: 22,
                can_make_death_saving_throws: true,
                attacks: vec![AttackDefinition {
                    name: String::from("Longsword"),
                    attack_bonus: AttackBonus::Calculated {
                        ability: Ability::Strength,
                        is_proficient: true,
                        extra_bonus: 0,
                    },
                    damage: DiceExpression::parse("1d8+3").expect("valid dice expression"),
                    damage_type: DamageType::Slashing,
                }],
            },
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
                armor_class: 16,
                maximum_hit_points: 20,
                can_make_death_saving_throws: true,
                attacks: vec![AttackDefinition {
                    name: String::from("Warhammer"),
                    attack_bonus: AttackBonus::Calculated {
                        ability: Ability::Strength,
                        is_proficient: true,
                        extra_bonus: 0,
                    },
                    damage: DiceExpression::parse("1d8+2").expect("valid dice expression"),
                    damage_type: DamageType::Bludgeoning,
                }],
            },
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
                armor_class: 13,
                maximum_hit_points: 34,
                can_make_death_saving_throws: false,
                attacks: vec![AttackDefinition {
                    name: String::from("Greataxe"),
                    attack_bonus: AttackBonus::Set { value: 6 },
                    damage: DiceExpression::parse("1d12+4").expect("valid dice expression"),
                    damage_type: DamageType::Slashing,
                }],
            },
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
                armor_class: 15,
                maximum_hit_points: 7,
                can_make_death_saving_throws: false,
                attacks: vec![AttackDefinition {
                    name: String::from("Scimitar"),
                    attack_bonus: AttackBonus::Set { value: 4 },
                    damage: DiceExpression::parse("1d6+2").expect("valid dice expression"),
                    damage_type: DamageType::Slashing,
                }],
            },
        )
        .expect("a battle in setup accepts combatants");

    print_events(&battle, battle.event_log());

    let start_events: Vec<BattleEvent> = battle.start().expect("both sides are present");
    print_events(&battle, &start_events);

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
    let turn_order_events: Vec<BattleEvent> = battle
        .submit_dungeon_master_command(DungeonMasterCommand::SetTurnOrder {
            turn_order: turn_order_with_heroes_together,
        })
        .expect("every combatant is listed once");
    print_events(&battle, &turn_order_events);

    while let Some(active_turn) = battle.active_turns().first().copied() {
        let attacker_id: CombatantID = active_turn.combatant_id();
        let attacker_side_id: SideID = battle
            .combatant(attacker_id)
            .expect("the active combatant exists")
            .side_id();

        let mut target_id: Option<CombatantID> = None;
        for combatant in battle.combatants() {
            if combatant.side_id() != attacker_side_id && combatant.is_conscious() {
                target_id = Some(combatant.id());
                break;
            }
        }
        let target_id: CombatantID = match target_id {
            Some(target_id) => target_id,
            None => break,
        };

        let attack_events: Vec<BattleEvent> = battle
            .submit(Intent::Attack {
                attacker_id,
                target_id,
                attack_index: 0,
            })
            .expect("the active combatant can attack");
        print_events(&battle, &attack_events);

        if battle.phase() != BattlePhase::InProgress {
            break;
        }

        let end_turn_events: Vec<BattleEvent> = battle
            .submit(Intent::EndTurn {
                combatant_id: attacker_id,
            })
            .expect("the active combatant can end their turn");
        print_events(&battle, &end_turn_events);
    }

    println!();
    for combatant in battle.combatants() {
        println!(
            "{}: {}/{} HP, {}",
            combatant.name(),
            combatant.hit_points().current(),
            combatant.hit_points().maximum(),
            combatant.life_state()
        );
    }
}
