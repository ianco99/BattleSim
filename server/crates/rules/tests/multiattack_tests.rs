mod fixtures;

use fixtures::StatBlockBuilder;
use rules::actions::{ActionCost, BasicAction, ReadiedAction, ReadiedResponse};
use rules::attacks::AttackRange;
use rules::battlefields::{GridBattlefield, Position};
use rules::combat::{Battle, BattleEvent, DungeonMasterCommand, Intent, RuleViolation};
use rules::combatants::{CombatantID, SideID};
use rules::conditions::Condition;
use rules::dice::DiceRoller;
use rules::rulesets::Edition;

const MELEE: AttackRange = AttackRange::Melee { reach_in_feet: 5 };
const BITE: usize = 0;
const CLAWS: usize = 1;
const TAIL: usize = 2;
const MISS: u32 = 2;

fn cell(column: u32, row: u32) -> Position {
    GridBattlefield::position_of_cell(column, row)
}

fn beast() -> StatBlockBuilder {
    StatBlockBuilder::new("Beast")
        .hit_points(50)
        .attack_name("Bite")
        .additional_attack("Claws", MELEE)
        .additional_attack("Tail", MELEE)
}

fn bite_and_two_claws() -> StatBlockBuilder {
    beast()
        .multiattack_part(&["Bite"], 1)
        .multiattack_part(&["Claws"], 2)
}

struct Hunt {
    battle: Battle,
    beast_id: CombatantID,
    prey_id: CombatantID,
}

impl Hunt {
    fn start(beast: StatBlockBuilder, extra_die_results: &[u32]) -> Hunt {
        let mut die_results: Vec<u32> = vec![20, 1];
        die_results.extend_from_slice(extra_die_results);
        let mut battle: Battle = Battle::new(
            Edition::Srd51.create_ruleset(),
            Box::new(GridBattlefield::new(20, 20)),
            DiceRoller::preset(die_results),
        );
        let beast_id: CombatantID = battle
            .add_combatant(SideID::new(0), beast.build(), cell(5, 5))
            .unwrap();
        let prey_id: CombatantID = battle
            .add_combatant(
                SideID::new(1),
                StatBlockBuilder::new("Prey")
                    .hit_points(50)
                    .armor_class(15)
                    .build(),
                cell(6, 5),
            )
            .unwrap();
        battle.start().unwrap();
        Hunt {
            battle,
            beast_id,
            prey_id,
        }
    }

    fn attack_with(&mut self, attack_index: usize) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::Attack {
            attacker_id: self.beast_id,
            target_id: self.prey_id,
            attack_index,
        })
    }

    fn not_left(&self, attack_index: usize) -> RuleViolation {
        RuleViolation::NotLeftInMultiattack {
            combatant_id: self.beast_id,
            attack_index,
        }
    }

    fn action_already_used(&self) -> RuleViolation {
        RuleViolation::ActionAlreadyUsed {
            combatant_id: self.beast_id,
        }
    }
}

#[test]
fn a_creature_without_multiattack_attacks_once() {
    let mut hunt: Hunt = Hunt::start(beast(), &[MISS]);

    hunt.attack_with(BITE).unwrap();

    assert_eq!(hunt.attack_with(BITE), Err(hunt.action_already_used()));
}

#[test]
fn a_multiattack_allows_each_listed_attack_and_no_more() {
    let mut hunt: Hunt = Hunt::start(bite_and_two_claws(), &[MISS, MISS, MISS]);

    hunt.attack_with(BITE).unwrap();
    assert_eq!(hunt.attack_with(BITE), Err(hunt.not_left(BITE)));
    hunt.attack_with(CLAWS).unwrap();
    hunt.attack_with(CLAWS).unwrap();

    assert_eq!(hunt.attack_with(CLAWS), Err(hunt.action_already_used()));
}

#[test]
fn the_attacks_of_a_multiattack_come_in_any_order() {
    let mut hunt: Hunt = Hunt::start(bite_and_two_claws(), &[MISS, MISS, MISS]);

    for attack_index in [CLAWS, BITE, CLAWS] {
        hunt.attack_with(attack_index).unwrap();
    }
}

#[test]
fn a_multiattack_spends_a_single_action() {
    let mut hunt: Hunt = Hunt::start(bite_and_two_claws(), &[MISS, MISS]);

    hunt.attack_with(BITE).unwrap();
    hunt.attack_with(CLAWS).unwrap();

    let mut used_action_count: u32 = 0;
    for event in hunt.battle.event_log() {
        if matches!(event, BattleEvent::ActionUsed { .. }) {
            used_action_count += 1;
        }
    }
    assert_eq!(used_action_count, 1);
}

#[test]
fn an_attack_outside_the_multiattack_uses_up_the_whole_action() {
    let mut hunt: Hunt = Hunt::start(bite_and_two_claws(), &[MISS]);

    hunt.attack_with(TAIL).unwrap();

    assert_eq!(hunt.attack_with(BITE), Err(hunt.action_already_used()));
}

#[test]
fn an_attack_outside_the_multiattack_cannot_be_mixed_in() {
    let mut hunt: Hunt = Hunt::start(bite_and_two_claws(), &[MISS]);

    hunt.attack_with(BITE).unwrap();

    assert_eq!(hunt.attack_with(TAIL), Err(hunt.not_left(TAIL)));
}

#[test]
fn a_part_with_several_attacks_takes_any_mix_of_them() {
    let mut hunt: Hunt = Hunt::start(
        beast().multiattack_part(&["Bite", "Claws"], 2),
        &[MISS, MISS],
    );

    hunt.attack_with(CLAWS).unwrap();
    hunt.attack_with(BITE).unwrap();

    assert_eq!(hunt.attack_with(CLAWS), Err(hunt.action_already_used()));
}

#[test]
fn a_creature_can_move_between_the_attacks() {
    let mut hunt: Hunt = Hunt::start(bite_and_two_claws(), &[MISS, MISS]);

    hunt.attack_with(BITE).unwrap();
    hunt.battle
        .submit(Intent::Move {
            combatant_id: hunt.beast_id,
            waypoints: vec![cell(5, 4)],
        })
        .unwrap();

    assert!(hunt.attack_with(CLAWS).is_ok());
}

#[test]
fn no_other_action_fits_in_the_middle_of_a_multiattack() {
    let mut hunt: Hunt = Hunt::start(
        bite_and_two_claws().bonus_action_option(BasicAction::Dash),
        &[MISS, MISS],
    );
    hunt.attack_with(BITE).unwrap();

    let dash: Intent = Intent::Dash {
        combatant_id: hunt.beast_id,
        action_cost: ActionCost::Action,
    };
    assert_eq!(hunt.battle.submit(dash), Err(hunt.action_already_used()));
    hunt.battle
        .submit(Intent::Dash {
            combatant_id: hunt.beast_id,
            action_cost: ActionCost::BonusAction,
        })
        .unwrap();

    assert!(hunt.attack_with(CLAWS).is_ok());
}

#[test]
fn a_creature_that_dashed_cannot_start_a_multiattack() {
    let mut hunt: Hunt = Hunt::start(bite_and_two_claws(), &[]);
    hunt.battle
        .submit(Intent::Dash {
            combatant_id: hunt.beast_id,
            action_cost: ActionCost::Action,
        })
        .unwrap();

    assert_eq!(hunt.attack_with(BITE), Err(hunt.action_already_used()));
}

#[test]
fn a_stunned_creature_cannot_finish_its_multiattack() {
    let mut hunt: Hunt = Hunt::start(bite_and_two_claws(), &[MISS]);
    hunt.attack_with(BITE).unwrap();

    hunt.battle
        .submit_dungeon_master_command(DungeonMasterCommand::ApplyCondition {
            combatant_id: hunt.beast_id,
            condition: Condition::Stunned,
        })
        .unwrap();

    assert_eq!(
        hunt.attack_with(CLAWS),
        Err(RuleViolation::Incapacitated {
            combatant_id: hunt.beast_id
        })
    );
}

#[test]
fn unused_attacks_are_lost_when_the_turn_ends() {
    let mut hunt: Hunt = Hunt::start(bite_and_two_claws(), &[MISS, MISS]);
    hunt.attack_with(BITE).unwrap();

    for combatant_id in [hunt.beast_id, hunt.prey_id] {
        hunt.battle
            .submit(Intent::EndTurn { combatant_id })
            .unwrap();
    }

    assert!(hunt.battle.active_turns()[0].remaining_attacks().is_empty());
    assert!(hunt.attack_with(BITE).is_ok());
}

#[test]
fn an_opportunity_attack_is_a_single_attack() {
    let mut hunt: Hunt = Hunt::start(bite_and_two_claws(), &[MISS]);
    hunt.battle
        .submit(Intent::EndTurn {
            combatant_id: hunt.beast_id,
        })
        .unwrap();
    hunt.battle
        .submit(Intent::Move {
            combatant_id: hunt.prey_id,
            waypoints: vec![cell(9, 5)],
        })
        .unwrap();

    hunt.battle
        .submit(Intent::TakeOpportunityAttack {
            combatant_id: hunt.beast_id,
            attack_index: BITE,
        })
        .unwrap();

    assert!(hunt.battle.interrupted_move().is_none());
    assert_eq!(
        hunt.attack_with(CLAWS),
        Err(RuleViolation::NotThisCombatantsTurn {
            combatant_id: hunt.beast_id
        })
    );
}

#[test]
fn a_creature_cannot_ready_an_action_in_the_middle_of_a_multiattack() {
    let mut hunt: Hunt = Hunt::start(bite_and_two_claws(), &[MISS]);
    hunt.attack_with(BITE).unwrap();

    let ready: Intent = Intent::Ready {
        combatant_id: hunt.beast_id,
        readied_action: ReadiedAction {
            trigger: String::from("the prey moves"),
            response: ReadiedResponse::Attack {
                attack_index: CLAWS,
            },
        },
    };

    assert_eq!(hunt.battle.submit(ready), Err(hunt.action_already_used()));
}

#[test]
fn a_rejected_attack_leaves_the_multiattack_as_it_was() {
    let mut hunt: Hunt = Hunt::start(bite_and_two_claws(), &[MISS]);
    hunt.attack_with(BITE).unwrap();
    let event_count: usize = hunt.battle.event_log().len();

    hunt.attack_with(BITE).unwrap_err();

    assert_eq!(hunt.battle.event_log().len(), event_count);
    assert_eq!(
        hunt.battle.active_turns()[0]
            .remaining_attacks()
            .to_string(),
        "Claws x2"
    );
}

#[test]
fn a_replay_remembers_the_attacks_that_are_left() {
    let mut hunt: Hunt = Hunt::start(bite_and_two_claws(), &[MISS, MISS]);
    hunt.attack_with(CLAWS).unwrap();

    let replayed_battle: Battle = Battle::replay(
        Edition::Srd51.create_ruleset(),
        Box::new(GridBattlefield::new(20, 20)),
        DiceRoller::preset(vec![]),
        hunt.battle.event_log(),
    );

    assert_eq!(replayed_battle.active_turns(), hunt.battle.active_turns());
    assert_eq!(
        replayed_battle.active_turns()[0]
            .remaining_attacks()
            .to_string(),
        "Bite, Claws"
    );
}
