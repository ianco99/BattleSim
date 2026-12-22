mod fixtures;

use fixtures::StatBlockBuilder;
use rules::attacks::DamageType;
use rules::battlefields::{GridBattlefield, Position};
use rules::combat::{
    Battle, BattleEvent, BattlePhase, DungeonMasterCommand, Intent, RuleViolation,
};
use rules::combatants::{CombatantID, LifeState, SideID};
use rules::dice::DiceRoller;
use rules::rulesets::Edition;

const GRID_COLUMNS: u32 = 20;
const GRID_ROWS: u32 = 20;
const HEROES: u32 = 0;
const MONSTERS: u32 = 1;
const BRANNOC_MAXIMUM_HIT_POINTS: u32 = 20;

fn cell(column: u32, row: u32) -> Position {
    GridBattlefield::position_of_cell(column, row)
}

struct Skirmish {
    battle: Battle,
    brannoc_id: CombatantID,
    aldric_id: CombatantID,
    grukk_id: CombatantID,
}

impl Skirmish {
    fn start_with_grukk_then_brannoc_then_aldric(extra_die_results: Vec<u32>) -> Skirmish {
        let mut die_results: Vec<u32> = vec![10, 5, 20];
        die_results.extend(extra_die_results);

        let mut battle: Battle = Battle::new(
            Edition::Srd51.create_ruleset(),
            Box::new(GridBattlefield::new(GRID_COLUMNS, GRID_ROWS)),
            DiceRoller::preset(die_results),
        );
        let brannoc_id: CombatantID = battle
            .add_combatant(
                SideID::new(HEROES),
                StatBlockBuilder::new("Brannoc")
                    .hit_points(BRANNOC_MAXIMUM_HIT_POINTS)
                    .makes_death_saving_throws()
                    .build(),
                cell(0, 0),
            )
            .unwrap();
        let aldric_id: CombatantID = battle
            .add_combatant(
                SideID::new(HEROES),
                StatBlockBuilder::new("Aldric")
                    .hit_points(50)
                    .makes_death_saving_throws()
                    .build(),
                cell(0, 1),
            )
            .unwrap();
        let grukk_id: CombatantID = battle
            .add_combatant(
                SideID::new(MONSTERS),
                StatBlockBuilder::new("Grukk").hit_points(50).build(),
                cell(1, 0),
            )
            .unwrap();
        battle.start().unwrap();

        Skirmish {
            battle,
            brannoc_id,
            aldric_id,
            grukk_id,
        }
    }

    fn deal_damage(&mut self, combatant_id: CombatantID, amount: u32) {
        self.battle
            .submit_dungeon_master_command(DungeonMasterCommand::DealDamage {
                combatant_id,
                amount,
                damage_type: DamageType::Bludgeoning,
            })
            .unwrap();
    }

    fn knock_out_brannoc(&mut self) {
        self.deal_damage(self.brannoc_id, BRANNOC_MAXIMUM_HIT_POINTS);
    }

    fn grukk_attacks_brannoc(&mut self) {
        self.battle
            .submit(Intent::Attack {
                attacker_id: self.grukk_id,
                target_id: self.brannoc_id,
                attack_index: 0,
            })
            .unwrap();
    }

    fn end_turn(&mut self, combatant_id: CombatantID) {
        self.battle
            .submit(Intent::EndTurn { combatant_id })
            .unwrap();
    }

    fn finish_round_after_grukk(&mut self) {
        self.end_turn(self.aldric_id);
        self.end_turn(self.grukk_id);
    }

    fn life_state_of(&self, combatant_id: CombatantID) -> LifeState {
        self.battle.combatant(combatant_id).unwrap().life_state()
    }

    fn hit_points_of(&self, combatant_id: CombatantID) -> u32 {
        self.battle
            .combatant(combatant_id)
            .unwrap()
            .hit_points()
            .current()
    }

    fn active_combatant_ids(&self) -> Vec<CombatantID> {
        let mut active_combatant_ids: Vec<CombatantID> = Vec::new();
        for active_turn in self.battle.active_turns() {
            active_combatant_ids.push(active_turn.combatant_id());
        }
        active_combatant_ids
    }

    fn death_saving_throws_rolled_by(&self, combatant_id: CombatantID) -> usize {
        let mut death_saving_throw_count: usize = 0;
        for event in self.battle.event_log() {
            if let BattleEvent::DeathSavingThrowRolled {
                combatant_id: rolling_combatant_id,
                ..
            } = event
                && *rolling_combatant_id == combatant_id
            {
                death_saving_throw_count += 1;
            }
        }
        death_saving_throw_count
    }
}

fn dying(successes: u32, failures: u32) -> LifeState {
    LifeState::Dying {
        successes,
        failures,
    }
}

#[test]
fn a_character_dropped_to_zero_hit_points_is_dying_and_the_battle_goes_on() {
    let mut skirmish: Skirmish = Skirmish::start_with_grukk_then_brannoc_then_aldric(vec![]);

    skirmish.knock_out_brannoc();

    assert_eq!(skirmish.life_state_of(skirmish.brannoc_id), dying(0, 0));
    assert_eq!(skirmish.hit_points_of(skirmish.brannoc_id), 0);
    assert_eq!(skirmish.battle.phase(), BattlePhase::InProgress);
}

#[test]
fn a_monster_dropped_to_zero_hit_points_dies() {
    let mut skirmish: Skirmish = Skirmish::start_with_grukk_then_brannoc_then_aldric(vec![]);

    skirmish.deal_damage(skirmish.grukk_id, 50);

    assert_eq!(skirmish.life_state_of(skirmish.grukk_id), LifeState::Dead);
    assert_eq!(
        skirmish.battle.phase(),
        BattlePhase::Ended {
            winning_side_id: Some(SideID::new(HEROES))
        }
    );
}

#[test]
fn a_dying_creature_rolls_at_the_start_of_its_turn_and_then_its_turn_ends() {
    let mut skirmish: Skirmish = Skirmish::start_with_grukk_then_brannoc_then_aldric(vec![12]);
    skirmish.knock_out_brannoc();

    skirmish.end_turn(skirmish.grukk_id);

    assert_eq!(skirmish.life_state_of(skirmish.brannoc_id), dying(1, 0));
    assert_eq!(skirmish.active_combatant_ids(), vec![skirmish.aldric_id]);
}

#[test]
fn three_successes_make_a_creature_stable_and_stable_creatures_skip_their_turn() {
    let mut skirmish: Skirmish =
        Skirmish::start_with_grukk_then_brannoc_then_aldric(vec![10, 15, 18]);
    skirmish.knock_out_brannoc();

    skirmish.end_turn(skirmish.grukk_id);
    skirmish.finish_round_after_grukk();
    skirmish.finish_round_after_grukk();
    assert_eq!(
        skirmish.life_state_of(skirmish.brannoc_id),
        LifeState::Stable
    );

    skirmish.finish_round_after_grukk();

    assert_eq!(skirmish.battle.round(), 4);
    assert_eq!(skirmish.active_combatant_ids(), vec![skirmish.aldric_id]);
    assert_eq!(
        skirmish.death_saving_throws_rolled_by(skirmish.brannoc_id),
        3
    );
}

#[test]
fn three_failures_kill_the_creature() {
    let mut skirmish: Skirmish = Skirmish::start_with_grukk_then_brannoc_then_aldric(vec![5, 1]);
    skirmish.knock_out_brannoc();

    skirmish.end_turn(skirmish.grukk_id);
    assert_eq!(skirmish.life_state_of(skirmish.brannoc_id), dying(0, 1));

    skirmish.finish_round_after_grukk();

    assert_eq!(skirmish.life_state_of(skirmish.brannoc_id), LifeState::Dead);
    assert_eq!(skirmish.active_combatant_ids(), vec![skirmish.aldric_id]);
}

#[test]
fn a_natural_twenty_restores_one_hit_point_and_the_creature_keeps_its_turn() {
    let mut skirmish: Skirmish = Skirmish::start_with_grukk_then_brannoc_then_aldric(vec![20]);
    skirmish.knock_out_brannoc();

    skirmish.end_turn(skirmish.grukk_id);

    assert_eq!(
        skirmish.life_state_of(skirmish.brannoc_id),
        LifeState::Alive
    );
    assert_eq!(skirmish.hit_points_of(skirmish.brannoc_id), 1);
    assert_eq!(skirmish.active_combatant_ids(), vec![skirmish.brannoc_id]);
}

#[test]
fn damage_on_a_dying_creature_adds_a_failure() {
    let mut skirmish: Skirmish = Skirmish::start_with_grukk_then_brannoc_then_aldric(vec![]);
    skirmish.knock_out_brannoc();

    skirmish.deal_damage(skirmish.brannoc_id, 5);

    assert_eq!(skirmish.life_state_of(skirmish.brannoc_id), dying(0, 1));
}

#[test]
fn any_hit_from_within_five_feet_on_a_dying_creature_is_critical_and_adds_two_failures() {
    let mut skirmish: Skirmish =
        Skirmish::start_with_grukk_then_brannoc_then_aldric(vec![15, 2, 3, 5]);
    skirmish.knock_out_brannoc();

    skirmish.grukk_attacks_brannoc();

    assert_eq!(skirmish.life_state_of(skirmish.brannoc_id), dying(0, 2));
}

#[test]
fn damage_beyond_zero_equal_to_maximum_hit_points_kills_outright() {
    let mut skirmish: Skirmish = Skirmish::start_with_grukk_then_brannoc_then_aldric(vec![]);

    skirmish.deal_damage(skirmish.brannoc_id, BRANNOC_MAXIMUM_HIT_POINTS * 2);

    assert_eq!(skirmish.life_state_of(skirmish.brannoc_id), LifeState::Dead);
}

#[test]
fn damage_equal_to_maximum_hit_points_kills_a_dying_creature() {
    let mut skirmish: Skirmish = Skirmish::start_with_grukk_then_brannoc_then_aldric(vec![]);
    skirmish.knock_out_brannoc();

    skirmish.deal_damage(skirmish.brannoc_id, BRANNOC_MAXIMUM_HIT_POINTS);

    assert_eq!(skirmish.life_state_of(skirmish.brannoc_id), LifeState::Dead);
}

#[test]
fn healing_a_dying_creature_wakes_it_and_resets_its_death_saving_throws() {
    let mut skirmish: Skirmish = Skirmish::start_with_grukk_then_brannoc_then_aldric(vec![]);
    skirmish.knock_out_brannoc();
    skirmish.deal_damage(skirmish.brannoc_id, 5);

    skirmish
        .battle
        .submit_dungeon_master_command(DungeonMasterCommand::RestoreHitPoints {
            combatant_id: skirmish.brannoc_id,
            amount: 5,
        })
        .unwrap();
    assert_eq!(
        skirmish.life_state_of(skirmish.brannoc_id),
        LifeState::Alive
    );
    assert_eq!(skirmish.hit_points_of(skirmish.brannoc_id), 5);

    skirmish.deal_damage(skirmish.brannoc_id, 5);

    assert_eq!(skirmish.life_state_of(skirmish.brannoc_id), dying(0, 0));
}

#[test]
fn the_dead_cannot_regain_hit_points() {
    let mut skirmish: Skirmish = Skirmish::start_with_grukk_then_brannoc_then_aldric(vec![]);
    skirmish.deal_damage(skirmish.brannoc_id, BRANNOC_MAXIMUM_HIT_POINTS * 2);

    assert_eq!(
        skirmish
            .battle
            .submit_dungeon_master_command(DungeonMasterCommand::RestoreHitPoints {
                combatant_id: skirmish.brannoc_id,
                amount: 5,
            }),
        Err(RuleViolation::CannotHealTheDead {
            combatant_id: skirmish.brannoc_id
        })
    );
}

#[test]
fn a_creature_dropped_during_its_own_turn_loses_the_rest_of_it() {
    let mut skirmish: Skirmish = Skirmish::start_with_grukk_then_brannoc_then_aldric(vec![]);
    skirmish.end_turn(skirmish.grukk_id);
    assert_eq!(skirmish.active_combatant_ids(), vec![skirmish.brannoc_id]);

    skirmish.knock_out_brannoc();

    assert_eq!(skirmish.active_combatant_ids(), vec![skirmish.aldric_id]);
}

#[test]
fn a_side_with_only_dying_members_has_lost() {
    let mut skirmish: Skirmish = Skirmish::start_with_grukk_then_brannoc_then_aldric(vec![]);
    skirmish.knock_out_brannoc();

    skirmish.deal_damage(skirmish.aldric_id, 50);

    assert_eq!(skirmish.life_state_of(skirmish.aldric_id), dying(0, 0));
    assert_eq!(
        skirmish.battle.phase(),
        BattlePhase::Ended {
            winning_side_id: Some(SideID::new(MONSTERS))
        }
    );
}
