mod fixtures;

use fixtures::StatBlockBuilder;
use rules::attacks::{AttackBonus, AttackOutcome};
use rules::battlefields::{GridBattlefield, Position};
use rules::combat::{
    Battle, BattleEvent, BattlePhase, DungeonMasterCommand, Intent, RuleViolation, TurnSlot,
};
use rules::combatants::{Ability, CombatantID, LifeState, SideID};
use rules::dice::DiceRoller;
use rules::rulesets::Edition;

const GRID_COLUMNS: u32 = 20;
const GRID_ROWS: u32 = 20;
const HEROES: u32 = 0;
const MONSTERS: u32 = 1;

fn cell(column: u32, row: u32) -> Position {
    GridBattlefield::position_of_cell(column, row)
}

fn battle_with_preset_dice(die_results: Vec<u32>) -> Battle {
    Battle::new(
        Edition::Srd52.create_ruleset(),
        Box::new(GridBattlefield::new(GRID_COLUMNS, GRID_ROWS)),
        DiceRoller::preset(die_results),
    )
}

fn attack_outcome_in(events: &[BattleEvent]) -> Option<AttackOutcome> {
    for event in events {
        if let BattleEvent::AttackRolled { outcome, .. } = event {
            return Some(*outcome);
        }
    }
    None
}

fn attack_bonus_in(events: &[BattleEvent]) -> Option<i64> {
    for event in events {
        if let BattleEvent::AttackRolled { attack_bonus, .. } = event {
            return Some(*attack_bonus);
        }
    }
    None
}

fn damage_amounts_in(events: &[BattleEvent]) -> Vec<u32> {
    let mut damage_amounts: Vec<u32> = Vec::new();
    for event in events {
        if let BattleEvent::DamageDealt { amount, .. } = event {
            damage_amounts.push(*amount);
        }
    }
    damage_amounts
}

fn current_hit_points(battle: &Battle, combatant_id: CombatantID) -> u32 {
    battle
        .combatant(combatant_id)
        .unwrap()
        .hit_points()
        .current()
}

fn active_combatant_ids(battle: &Battle) -> Vec<CombatantID> {
    let mut active_combatant_ids: Vec<CombatantID> = Vec::new();
    for active_turn in battle.active_turns() {
        active_combatant_ids.push(active_turn.combatant_id());
    }
    active_combatant_ids
}

fn attack_with_first_weapon(attacker_id: CombatantID, target_id: CombatantID) -> Intent {
    Intent::Attack {
        attacker_id,
        target_id,
        attack_index: 0,
    }
}

#[test]
fn starting_requires_combatants_on_two_sides() {
    let mut battle: Battle = battle_with_preset_dice(vec![]);
    battle
        .add_combatant(
            SideID::new(HEROES),
            StatBlockBuilder::new("Ana").build(),
            cell(0, 0),
        )
        .unwrap();
    battle
        .add_combatant(
            SideID::new(HEROES),
            StatBlockBuilder::new("Bo").build(),
            cell(0, 1),
        )
        .unwrap();

    assert_eq!(battle.start(), Err(RuleViolation::NotEnoughSides));
}

#[test]
fn initiative_orders_by_total_then_initiative_bonus_then_join_order() {
    let mut battle: Battle = battle_with_preset_dice(vec![15, 13, 13]);
    let plodding_id: CombatantID = battle
        .add_combatant(
            SideID::new(HEROES),
            StatBlockBuilder::new("Plodding").build(),
            cell(0, 0),
        )
        .unwrap();
    let nimble_id: CombatantID = battle
        .add_combatant(
            SideID::new(MONSTERS),
            StatBlockBuilder::new("Nimble").dexterity(14).build(),
            cell(1, 0),
        )
        .unwrap();
    let also_nimble_id: CombatantID = battle
        .add_combatant(
            SideID::new(MONSTERS),
            StatBlockBuilder::new("Also Nimble").dexterity(14).build(),
            cell(1, 1),
        )
        .unwrap();
    battle.start().unwrap();

    assert_eq!(
        battle.turn_order(),
        &[
            TurnSlot::single(nimble_id),
            TurnSlot::single(also_nimble_id),
            TurnSlot::single(plodding_id)
        ]
    );
    for combatant_id in [plodding_id, nimble_id, also_nimble_id] {
        assert_eq!(battle.initiative_total(combatant_id), Some(15));
    }
    assert_eq!(active_combatant_ids(&battle), vec![nimble_id]);
}

#[test]
fn a_natural_twenty_is_a_critical_hit_that_doubles_the_damage_dice() {
    let mut battle: Battle = battle_with_preset_dice(vec![20, 1, 20, 3, 5]);
    let attacker_id: CombatantID = battle
        .add_combatant(
            SideID::new(HEROES),
            StatBlockBuilder::new("Attacker").build(),
            cell(0, 0),
        )
        .unwrap();
    let defender_id: CombatantID = battle
        .add_combatant(
            SideID::new(MONSTERS),
            StatBlockBuilder::new("Defender")
                .armor_class(30)
                .hit_points(50)
                .build(),
            cell(1, 0),
        )
        .unwrap();
    battle.start().unwrap();

    let events: Vec<BattleEvent> = battle
        .submit(attack_with_first_weapon(attacker_id, defender_id))
        .unwrap();

    assert_eq!(attack_outcome_in(&events), Some(AttackOutcome::CriticalHit));
    assert_eq!(damage_amounts_in(&events), vec![3 + 5 + 3]);
    assert_eq!(current_hit_points(&battle, defender_id), 50 - 11);
}

#[test]
fn a_natural_one_misses_even_when_the_total_beats_armor_class() {
    let mut battle: Battle = battle_with_preset_dice(vec![20, 1, 1]);
    let attacker_id: CombatantID = battle
        .add_combatant(
            SideID::new(HEROES),
            StatBlockBuilder::new("Attacker")
                .set_attack_bonus(50)
                .build(),
            cell(0, 0),
        )
        .unwrap();
    let defender_id: CombatantID = battle
        .add_combatant(
            SideID::new(MONSTERS),
            StatBlockBuilder::new("Defender").hit_points(50).build(),
            cell(1, 0),
        )
        .unwrap();
    battle.start().unwrap();

    let events: Vec<BattleEvent> = battle
        .submit(attack_with_first_weapon(attacker_id, defender_id))
        .unwrap();

    assert_eq!(attack_outcome_in(&events), Some(AttackOutcome::Miss));
    assert!(damage_amounts_in(&events).is_empty());
    assert_eq!(current_hit_points(&battle, defender_id), 50);
}

#[test]
fn an_attack_total_equal_to_armor_class_hits() {
    let mut battle: Battle = battle_with_preset_dice(vec![20, 1, 10, 4]);
    let attacker_id: CombatantID = battle
        .add_combatant(
            SideID::new(HEROES),
            StatBlockBuilder::new("Attacker")
                .set_attack_bonus(5)
                .build(),
            cell(0, 0),
        )
        .unwrap();
    let defender_id: CombatantID = battle
        .add_combatant(
            SideID::new(MONSTERS),
            StatBlockBuilder::new("Defender")
                .armor_class(15)
                .hit_points(50)
                .build(),
            cell(1, 0),
        )
        .unwrap();
    battle.start().unwrap();

    let events: Vec<BattleEvent> = battle
        .submit(attack_with_first_weapon(attacker_id, defender_id))
        .unwrap();

    assert_eq!(attack_outcome_in(&events), Some(AttackOutcome::Hit));
    assert_eq!(damage_amounts_in(&events), vec![4 + 3]);
}

#[test]
fn an_attack_total_below_armor_class_misses() {
    let mut battle: Battle = battle_with_preset_dice(vec![20, 1, 9]);
    let attacker_id: CombatantID = battle
        .add_combatant(
            SideID::new(HEROES),
            StatBlockBuilder::new("Attacker")
                .set_attack_bonus(5)
                .build(),
            cell(0, 0),
        )
        .unwrap();
    let defender_id: CombatantID = battle
        .add_combatant(
            SideID::new(MONSTERS),
            StatBlockBuilder::new("Defender").armor_class(15).build(),
            cell(1, 0),
        )
        .unwrap();
    battle.start().unwrap();

    let events: Vec<BattleEvent> = battle
        .submit(attack_with_first_weapon(attacker_id, defender_id))
        .unwrap();

    assert_eq!(attack_outcome_in(&events), Some(AttackOutcome::Miss));
}

#[test]
fn a_calculated_attack_bonus_adds_the_ability_modifier_and_proficiency() {
    let mut battle: Battle = battle_with_preset_dice(vec![20, 1, 10, 4]);
    let attacker_id: CombatantID = battle
        .add_combatant(
            SideID::new(HEROES),
            StatBlockBuilder::new("Attacker")
                .strength(16)
                .proficiency_bonus(2)
                .attack_bonus(AttackBonus::Calculated {
                    ability: Ability::Strength,
                    is_proficient: true,
                    extra_bonus: 1,
                })
                .build(),
            cell(0, 0),
        )
        .unwrap();
    let defender_id: CombatantID = battle
        .add_combatant(
            SideID::new(MONSTERS),
            StatBlockBuilder::new("Defender").hit_points(50).build(),
            cell(1, 0),
        )
        .unwrap();
    battle.start().unwrap();

    let events: Vec<BattleEvent> = battle
        .submit(attack_with_first_weapon(attacker_id, defender_id))
        .unwrap();

    assert_eq!(attack_bonus_in(&events), Some(3 + 2 + 1));
}

#[test]
fn the_dungeon_master_can_change_an_attack_bonus() {
    let mut battle: Battle = battle_with_preset_dice(vec![20, 1, 10, 4]);
    let attacker_id: CombatantID = battle
        .add_combatant(
            SideID::new(HEROES),
            StatBlockBuilder::new("Attacker")
                .set_attack_bonus(2)
                .build(),
            cell(0, 0),
        )
        .unwrap();
    let defender_id: CombatantID = battle
        .add_combatant(
            SideID::new(MONSTERS),
            StatBlockBuilder::new("Defender").hit_points(50).build(),
            cell(1, 0),
        )
        .unwrap();

    battle
        .submit_dungeon_master_command(DungeonMasterCommand::SetAttackBonus {
            combatant_id: attacker_id,
            attack_index: 0,
            attack_bonus: AttackBonus::Set { value: 9 },
        })
        .unwrap();
    battle.start().unwrap();
    let events: Vec<BattleEvent> = battle
        .submit(attack_with_first_weapon(attacker_id, defender_id))
        .unwrap();

    assert_eq!(attack_bonus_in(&events), Some(9));
    assert_eq!(
        battle.submit_dungeon_master_command(DungeonMasterCommand::SetAttackBonus {
            combatant_id: attacker_id,
            attack_index: 3,
            attack_bonus: AttackBonus::Set { value: 9 },
        }),
        Err(RuleViolation::UnknownAttack {
            combatant_id: attacker_id,
            attack_index: 3
        })
    );
}

#[test]
fn a_second_attack_in_the_same_turn_is_rejected_and_records_nothing() {
    let mut battle: Battle = battle_with_preset_dice(vec![20, 1, 9]);
    let attacker_id: CombatantID = battle
        .add_combatant(
            SideID::new(HEROES),
            StatBlockBuilder::new("Attacker").build(),
            cell(0, 0),
        )
        .unwrap();
    let defender_id: CombatantID = battle
        .add_combatant(
            SideID::new(MONSTERS),
            StatBlockBuilder::new("Defender").armor_class(15).build(),
            cell(1, 0),
        )
        .unwrap();
    battle.start().unwrap();
    battle
        .submit(attack_with_first_weapon(attacker_id, defender_id))
        .unwrap();
    let event_count_before_second_attack: usize = battle.event_log().len();

    let second_attack_result: Result<Vec<BattleEvent>, RuleViolation> =
        battle.submit(attack_with_first_weapon(attacker_id, defender_id));

    assert_eq!(
        second_attack_result,
        Err(RuleViolation::ActionAlreadyUsed {
            combatant_id: attacker_id
        })
    );
    assert_eq!(battle.event_log().len(), event_count_before_second_attack);
}

#[test]
fn acting_out_of_turn_is_rejected() {
    let mut battle: Battle = battle_with_preset_dice(vec![20, 1]);
    let attacker_id: CombatantID = battle
        .add_combatant(
            SideID::new(HEROES),
            StatBlockBuilder::new("Attacker").build(),
            cell(0, 0),
        )
        .unwrap();
    let defender_id: CombatantID = battle
        .add_combatant(
            SideID::new(MONSTERS),
            StatBlockBuilder::new("Defender").build(),
            cell(1, 0),
        )
        .unwrap();
    battle.start().unwrap();

    assert_eq!(
        battle.submit(attack_with_first_weapon(defender_id, attacker_id)),
        Err(RuleViolation::NotThisCombatantsTurn {
            combatant_id: defender_id
        })
    );
    assert_eq!(
        battle.submit(Intent::EndTurn {
            combatant_id: defender_id
        }),
        Err(RuleViolation::NotThisCombatantsTurn {
            combatant_id: defender_id
        })
    );
}

#[test]
fn dropping_the_last_enemy_to_zero_hit_points_ends_the_battle() {
    let mut battle: Battle = battle_with_preset_dice(vec![20, 1, 15, 4]);
    let attacker_id: CombatantID = battle
        .add_combatant(
            SideID::new(HEROES),
            StatBlockBuilder::new("Attacker").build(),
            cell(0, 0),
        )
        .unwrap();
    let defender_id: CombatantID = battle
        .add_combatant(
            SideID::new(MONSTERS),
            StatBlockBuilder::new("Defender").hit_points(5).build(),
            cell(1, 0),
        )
        .unwrap();
    battle.start().unwrap();

    let events: Vec<BattleEvent> = battle
        .submit(attack_with_first_weapon(attacker_id, defender_id))
        .unwrap();

    assert_eq!(current_hit_points(&battle, defender_id), 0);
    assert_eq!(
        battle.combatant(defender_id).unwrap().life_state(),
        LifeState::Dead
    );
    assert_eq!(
        events.last(),
        Some(&BattleEvent::BattleEnded {
            winning_side_id: Some(SideID::new(HEROES))
        })
    );
    assert_eq!(
        battle.phase(),
        BattlePhase::Ended {
            winning_side_id: Some(SideID::new(HEROES))
        }
    );
    assert!(battle.active_turns().is_empty());
    assert_eq!(
        battle.submit(Intent::EndTurn {
            combatant_id: attacker_id
        }),
        Err(RuleViolation::BattleIsOver)
    );
}

#[test]
fn turns_skip_dead_combatants_and_a_new_round_starts_after_the_last_turn() {
    let mut battle: Battle = battle_with_preset_dice(vec![20, 10, 5, 15, 4]);
    let hero_id: CombatantID = battle
        .add_combatant(
            SideID::new(HEROES),
            StatBlockBuilder::new("Hero").hit_points(50).build(),
            cell(0, 0),
        )
        .unwrap();
    let weak_goblin_id: CombatantID = battle
        .add_combatant(
            SideID::new(MONSTERS),
            StatBlockBuilder::new("Weak Goblin").hit_points(5).build(),
            cell(1, 0),
        )
        .unwrap();
    let strong_goblin_id: CombatantID = battle
        .add_combatant(
            SideID::new(MONSTERS),
            StatBlockBuilder::new("Strong Goblin")
                .hit_points(50)
                .build(),
            cell(1, 1),
        )
        .unwrap();
    battle.start().unwrap();

    battle
        .submit(attack_with_first_weapon(hero_id, weak_goblin_id))
        .unwrap();
    assert_eq!(
        battle.submit(attack_with_first_weapon(hero_id, weak_goblin_id)),
        Err(RuleViolation::ActionAlreadyUsed {
            combatant_id: hero_id
        })
    );
    battle
        .submit(Intent::EndTurn {
            combatant_id: hero_id,
        })
        .unwrap();

    assert_eq!(battle.phase(), BattlePhase::InProgress);
    assert_eq!(battle.round(), 1);
    assert_eq!(active_combatant_ids(&battle), vec![strong_goblin_id]);

    battle
        .submit(Intent::EndTurn {
            combatant_id: strong_goblin_id,
        })
        .unwrap();

    assert_eq!(battle.round(), 2);
    assert_eq!(active_combatant_ids(&battle), vec![hero_id]);
    assert!(!battle.active_turns()[0].has_used_action());
    assert_eq!(
        battle.submit(attack_with_first_weapon(hero_id, weak_goblin_id)),
        Err(RuleViolation::TargetIsDead {
            target_id: weak_goblin_id
        })
    );
}

#[test]
fn replaying_the_event_log_rebuilds_the_same_battle() {
    let mut battle: Battle = Battle::new(
        Edition::Srd51.create_ruleset(),
        Box::new(GridBattlefield::new(GRID_COLUMNS, GRID_ROWS)),
        DiceRoller::seeded(7),
    );
    let hero_id: CombatantID = battle
        .add_combatant(
            SideID::new(HEROES),
            StatBlockBuilder::new("Hero")
                .armor_class(14)
                .hit_points(30)
                .set_attack_bonus(5)
                .makes_death_saving_throws()
                .build(),
            cell(0, 0),
        )
        .unwrap();
    let monster_id: CombatantID = battle
        .add_combatant(
            SideID::new(MONSTERS),
            StatBlockBuilder::new("Monster")
                .armor_class(13)
                .hit_points(30)
                .set_attack_bonus(4)
                .build(),
            cell(1, 0),
        )
        .unwrap();
    battle.start().unwrap();

    while let Some(active_turn) = battle.active_turns().first().copied() {
        let attacker_id: CombatantID = active_turn.combatant_id();
        let target_id: CombatantID = if attacker_id == hero_id {
            monster_id
        } else {
            hero_id
        };
        battle
            .submit(attack_with_first_weapon(attacker_id, target_id))
            .unwrap();
        if battle.phase() != BattlePhase::InProgress {
            break;
        }
        battle
            .submit(Intent::EndTurn {
                combatant_id: attacker_id,
            })
            .unwrap();
    }

    let replayed_battle: Battle = Battle::replay(
        Edition::Srd51.create_ruleset(),
        Box::new(GridBattlefield::new(GRID_COLUMNS, GRID_ROWS)),
        DiceRoller::seeded(0),
        battle.event_log(),
    );

    assert_eq!(replayed_battle.event_log(), battle.event_log());
    assert_eq!(replayed_battle.phase(), battle.phase());
    assert_eq!(replayed_battle.round(), battle.round());
    assert_eq!(replayed_battle.active_turns(), battle.active_turns());
    assert_eq!(replayed_battle.turn_order(), battle.turn_order());
    for combatant_id in [hero_id, monster_id] {
        assert_eq!(
            replayed_battle.combatant(combatant_id),
            battle.combatant(combatant_id)
        );
    }
}
