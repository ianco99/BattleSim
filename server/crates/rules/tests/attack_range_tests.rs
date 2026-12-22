mod fixtures;

use fixtures::StatBlockBuilder;
use rules::attacks::{AttackRange, DamageType};
use rules::battlefields::{GridBattlefield, Position};
use rules::combat::{Battle, BattleEvent, DungeonMasterCommand, Intent, RuleViolation};
use rules::combatants::{CombatantID, SideID};
use rules::dice::{D20Roll, DiceRoller};
use rules::rulesets::Edition;

const GRID_COLUMNS: u32 = 20;
const GRID_ROWS: u32 = 20;
const HEROES: u32 = 0;
const MONSTERS: u32 = 1;
const SHORTBOW_RANGE: AttackRange = AttackRange::Ranged {
    normal_range_in_feet: 20,
    long_range_in_feet: 60,
};

fn cell(column: u32, row: u32) -> Position {
    GridBattlefield::position_of_cell(column, row)
}

struct ShootingRange {
    battle: Battle,
    attacker_id: CombatantID,
    target_id: CombatantID,
}

impl ShootingRange {
    fn start(
        attack_range: AttackRange,
        target_position: Position,
        die_results: Vec<u32>,
    ) -> ShootingRange {
        let mut initiative_and_attack_dice: Vec<u32> = vec![20, 1];
        initiative_and_attack_dice.extend(die_results);

        let mut battle: Battle = Battle::new(
            Edition::Srd52.create_ruleset(),
            Box::new(GridBattlefield::new(GRID_COLUMNS, GRID_ROWS)),
            DiceRoller::preset(initiative_and_attack_dice),
        );
        let attacker_id: CombatantID = battle
            .add_combatant(
                SideID::new(HEROES),
                StatBlockBuilder::new("Attacker")
                    .attack_range(attack_range)
                    .build(),
                cell(0, 0),
            )
            .unwrap();
        let target_id: CombatantID = battle
            .add_combatant(
                SideID::new(MONSTERS),
                StatBlockBuilder::new("Target").hit_points(50).build(),
                target_position,
            )
            .unwrap();
        battle.start().unwrap();

        ShootingRange {
            battle,
            attacker_id,
            target_id,
        }
    }

    fn attack(&mut self) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::Attack {
            attacker_id: self.attacker_id,
            target_id: self.target_id,
            attack_index: 0,
        })
    }
}

fn attack_roll_in(events: &[BattleEvent]) -> Option<D20Roll> {
    for event in events {
        if let BattleEvent::AttackRolled { attack_roll, .. } = event {
            return Some(*attack_roll);
        }
    }
    None
}

fn distance_in(events: &[BattleEvent]) -> Option<u32> {
    for event in events {
        if let BattleEvent::AttackRolled {
            distance_in_feet, ..
        } = event
        {
            return Some(*distance_in_feet);
        }
    }
    None
}

#[test]
fn a_melee_attack_reaches_an_adjacent_target_even_diagonally() {
    let mut shooting_range: ShootingRange = ShootingRange::start(
        AttackRange::Melee { reach_in_feet: 5 },
        cell(1, 1),
        vec![10, 4],
    );

    let events: Vec<BattleEvent> = shooting_range.attack().unwrap();

    assert_eq!(distance_in(&events), Some(5));
}

#[test]
fn a_melee_attack_beyond_reach_is_rejected_and_keeps_the_action() {
    let mut shooting_range: ShootingRange =
        ShootingRange::start(AttackRange::Melee { reach_in_feet: 5 }, cell(2, 0), vec![]);

    assert_eq!(
        shooting_range.attack(),
        Err(RuleViolation::TargetOutOfRange {
            target_id: shooting_range.target_id,
            distance_in_feet: 10,
            attack_range: AttackRange::Melee { reach_in_feet: 5 }
        })
    );
    assert!(!shooting_range.battle.active_turns()[0].has_used_action());
}

#[test]
fn a_reach_weapon_hits_two_squares_away() {
    let mut shooting_range: ShootingRange = ShootingRange::start(
        AttackRange::Melee { reach_in_feet: 10 },
        cell(2, 2),
        vec![10, 4],
    );

    let events: Vec<BattleEvent> = shooting_range.attack().unwrap();

    assert_eq!(distance_in(&events), Some(10));
}

#[test]
fn a_ranged_attack_within_normal_range_rolls_one_die() {
    let mut shooting_range: ShootingRange =
        ShootingRange::start(SHORTBOW_RANGE, cell(4, 0), vec![15, 4]);

    let events: Vec<BattleEvent> = shooting_range.attack().unwrap();

    assert_eq!(
        attack_roll_in(&events),
        Some(D20Roll::Normal { die_result: 15 })
    );
}

#[test]
fn a_ranged_attack_beyond_normal_range_has_disadvantage() {
    let mut shooting_range: ShootingRange =
        ShootingRange::start(SHORTBOW_RANGE, cell(8, 0), vec![15, 4]);

    let events: Vec<BattleEvent> = shooting_range.attack().unwrap();

    assert_eq!(
        attack_roll_in(&events),
        Some(D20Roll::Disadvantage {
            first_die_result: 15,
            second_die_result: 4
        })
    );
}

#[test]
fn a_ranged_attack_beyond_long_range_is_rejected() {
    let mut shooting_range: ShootingRange =
        ShootingRange::start(SHORTBOW_RANGE, cell(13, 0), vec![]);

    assert_eq!(
        shooting_range.attack(),
        Err(RuleViolation::TargetOutOfRange {
            target_id: shooting_range.target_id,
            distance_in_feet: 65,
            attack_range: SHORTBOW_RANGE
        })
    );
}

#[test]
fn a_ranged_attack_with_a_conscious_enemy_within_five_feet_has_disadvantage() {
    let mut shooting_range: ShootingRange =
        ShootingRange::start(SHORTBOW_RANGE, cell(1, 0), vec![15, 4]);

    let events: Vec<BattleEvent> = shooting_range.attack().unwrap();

    assert_eq!(
        attack_roll_in(&events),
        Some(D20Roll::Disadvantage {
            first_die_result: 15,
            second_die_result: 4
        })
    );
}

#[test]
fn an_enemy_that_cannot_act_does_not_crowd_a_ranged_attack() {
    let mut battle: Battle = Battle::new(
        Edition::Srd52.create_ruleset(),
        Box::new(GridBattlefield::new(GRID_COLUMNS, GRID_ROWS)),
        DiceRoller::preset(vec![20, 1, 1, 15, 4]),
    );
    let archer_id: CombatantID = battle
        .add_combatant(
            SideID::new(HEROES),
            StatBlockBuilder::new("Archer")
                .attack_range(SHORTBOW_RANGE)
                .build(),
            cell(0, 0),
        )
        .unwrap();
    let dying_bandit_id: CombatantID = battle
        .add_combatant(
            SideID::new(MONSTERS),
            StatBlockBuilder::new("Dying Bandit")
                .makes_death_saving_throws()
                .build(),
            cell(1, 0),
        )
        .unwrap();
    let distant_bandit_id: CombatantID = battle
        .add_combatant(
            SideID::new(MONSTERS),
            StatBlockBuilder::new("Distant Bandit")
                .hit_points(50)
                .build(),
            cell(4, 0),
        )
        .unwrap();
    battle.start().unwrap();
    battle
        .submit_dungeon_master_command(DungeonMasterCommand::DealDamage {
            combatant_id: dying_bandit_id,
            amount: 10,
            damage_type: DamageType::Slashing,
        })
        .unwrap();

    let events: Vec<BattleEvent> = battle
        .submit(Intent::Attack {
            attacker_id: archer_id,
            target_id: distant_bandit_id,
            attack_index: 0,
        })
        .unwrap();

    assert_eq!(
        attack_roll_in(&events),
        Some(D20Roll::Normal { die_result: 15 })
    );
}
