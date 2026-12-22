mod fixtures;

use fixtures::StatBlockBuilder;
use rules::battlefields::{GridBattlefield, Position};
use rules::combat::{Battle, DungeonMasterCommand, Intent, RuleViolation, TurnSlot};
use rules::combatants::{CombatantID, SideID};
use rules::dice::DiceRoller;
use rules::rulesets::Edition;

const GRID_COLUMNS: u32 = 20;
const GRID_ROWS: u32 = 20;
const HEROES: u32 = 0;
const MONSTERS: u32 = 1;
const UNKNOWN_COMBATANT: u32 = 99;

fn cell(column: u32, row: u32) -> Position {
    GridBattlefield::position_of_cell(column, row)
}

struct Party {
    battle: Battle,
    ana_id: CombatantID,
    bo_id: CombatantID,
    goblin_id: CombatantID,
}

impl Party {
    fn start_with_ana_then_bo_then_goblin(extra_die_results: Vec<u32>) -> Party {
        let mut die_results: Vec<u32> = vec![15, 15, 10];
        die_results.extend(extra_die_results);

        let mut battle: Battle = Battle::new(
            Edition::Srd52.create_ruleset(),
            Box::new(GridBattlefield::new(GRID_COLUMNS, GRID_ROWS)),
            DiceRoller::preset(die_results),
        );
        let ana_id: CombatantID = battle
            .add_combatant(
                SideID::new(HEROES),
                StatBlockBuilder::new("Ana").build(),
                cell(0, 0),
            )
            .unwrap();
        let bo_id: CombatantID = battle
            .add_combatant(
                SideID::new(HEROES),
                StatBlockBuilder::new("Bo").build(),
                cell(0, 1),
            )
            .unwrap();
        let goblin_id: CombatantID = battle
            .add_combatant(
                SideID::new(MONSTERS),
                StatBlockBuilder::new("Goblin").hit_points(30).build(),
                cell(1, 0),
            )
            .unwrap();
        battle.start().unwrap();

        Party {
            battle,
            ana_id,
            bo_id,
            goblin_id,
        }
    }

    fn set_turn_order(&mut self, turn_order: Vec<TurnSlot>) -> Result<(), RuleViolation> {
        self.battle
            .submit_dungeon_master_command(DungeonMasterCommand::SetTurnOrder { turn_order })?;
        Ok(())
    }

    fn merge_ana_and_bo(&mut self) {
        self.set_turn_order(vec![
            TurnSlot::new(vec![self.ana_id, self.bo_id]),
            TurnSlot::single(self.goblin_id),
        ])
        .unwrap();
    }

    fn end_turn(&mut self, combatant_id: CombatantID) {
        self.battle
            .submit(Intent::EndTurn { combatant_id })
            .unwrap();
    }

    fn active_combatant_ids(&self) -> Vec<CombatantID> {
        let mut active_combatant_ids: Vec<CombatantID> = Vec::new();
        for active_turn in self.battle.active_turns() {
            active_combatant_ids.push(active_turn.combatant_id());
        }
        active_combatant_ids
    }
}

#[test]
fn merging_tied_allies_into_one_slot_gives_both_a_turn_at_once() {
    let mut party: Party = Party::start_with_ana_then_bo_then_goblin(vec![]);
    assert_eq!(party.active_combatant_ids(), vec![party.ana_id]);

    party.merge_ana_and_bo();

    assert_eq!(
        party.active_combatant_ids(),
        vec![party.ana_id, party.bo_id]
    );
    assert_eq!(party.battle.current_slot_index(), 0);
}

#[test]
fn a_shared_slot_ends_only_when_every_member_has_ended_their_turn() {
    let mut party: Party = Party::start_with_ana_then_bo_then_goblin(vec![]);
    party.merge_ana_and_bo();

    party.end_turn(party.ana_id);
    assert_eq!(party.active_combatant_ids(), vec![party.bo_id]);

    party.end_turn(party.bo_id);
    assert_eq!(party.active_combatant_ids(), vec![party.goblin_id]);
}

#[test]
fn members_of_a_shared_slot_start_together_every_round() {
    let mut party: Party = Party::start_with_ana_then_bo_then_goblin(vec![]);
    party.merge_ana_and_bo();

    party.end_turn(party.bo_id);
    party.end_turn(party.ana_id);
    party.end_turn(party.goblin_id);

    assert_eq!(party.battle.round(), 2);
    assert_eq!(
        party.active_combatant_ids(),
        vec![party.ana_id, party.bo_id]
    );
}

#[test]
fn each_member_of_a_shared_slot_has_their_own_action() {
    let mut party: Party = Party::start_with_ana_then_bo_then_goblin(vec![10, 4, 10, 4]);
    party.merge_ana_and_bo();
    let goblin_id: CombatantID = party.goblin_id;

    for attacker_id in [party.bo_id, party.ana_id] {
        party
            .battle
            .submit(Intent::Attack {
                attacker_id,
                target_id: goblin_id,
                attack_index: 0,
            })
            .unwrap();
    }

    assert_eq!(
        party
            .battle
            .combatant(goblin_id)
            .unwrap()
            .hit_points()
            .current(),
        30 - 7 - 7
    );
    assert_eq!(
        party.battle.submit(Intent::Attack {
            attacker_id: party.ana_id,
            target_id: goblin_id,
            attack_index: 0,
        }),
        Err(RuleViolation::ActionAlreadyUsed {
            combatant_id: party.ana_id
        })
    );
}

#[test]
fn reordering_moves_the_current_turn_to_its_new_slot() {
    let mut party: Party = Party::start_with_ana_then_bo_then_goblin(vec![]);

    party
        .set_turn_order(vec![
            TurnSlot::single(party.goblin_id),
            TurnSlot::single(party.ana_id),
            TurnSlot::single(party.bo_id),
        ])
        .unwrap();
    assert_eq!(party.battle.current_slot_index(), 1);
    assert_eq!(party.active_combatant_ids(), vec![party.ana_id]);

    party.end_turn(party.ana_id);
    assert_eq!(party.active_combatant_ids(), vec![party.bo_id]);

    party.end_turn(party.bo_id);
    assert_eq!(party.battle.round(), 2);
    assert_eq!(party.active_combatant_ids(), vec![party.goblin_id]);
}

#[test]
fn merging_an_ally_who_already_acted_this_round_does_not_give_a_second_turn() {
    let mut party: Party = Party::start_with_ana_then_bo_then_goblin(vec![]);
    party.end_turn(party.ana_id);
    assert_eq!(party.active_combatant_ids(), vec![party.bo_id]);

    party.merge_ana_and_bo();

    assert_eq!(party.active_combatant_ids(), vec![party.bo_id]);
    party.end_turn(party.bo_id);
    assert_eq!(party.active_combatant_ids(), vec![party.goblin_id]);
}

#[test]
fn the_turn_order_must_list_every_combatant_exactly_once() {
    let mut party: Party = Party::start_with_ana_then_bo_then_goblin(vec![]);
    let turn_order_before: Vec<TurnSlot> = party.battle.turn_order().to_vec();

    assert_eq!(
        party.set_turn_order(vec![TurnSlot::new(vec![party.ana_id, party.bo_id])]),
        Err(RuleViolation::TurnOrderMissesCombatant {
            combatant_id: party.goblin_id
        })
    );
    assert_eq!(
        party.set_turn_order(vec![
            TurnSlot::new(vec![party.ana_id, party.bo_id]),
            TurnSlot::new(vec![party.goblin_id, party.ana_id]),
        ]),
        Err(RuleViolation::TurnOrderRepeatsCombatant {
            combatant_id: party.ana_id
        })
    );
    assert_eq!(
        party.set_turn_order(vec![
            TurnSlot::new(vec![party.ana_id, party.bo_id, party.goblin_id]),
            TurnSlot::new(vec![]),
        ]),
        Err(RuleViolation::TurnOrderHasEmptySlot)
    );
    assert_eq!(
        party.set_turn_order(vec![
            TurnSlot::new(vec![party.ana_id, party.bo_id, party.goblin_id]),
            TurnSlot::single(CombatantID::new(UNKNOWN_COMBATANT)),
        ]),
        Err(RuleViolation::UnknownCombatant {
            combatant_id: CombatantID::new(UNKNOWN_COMBATANT)
        })
    );
    assert_eq!(party.battle.turn_order(), turn_order_before.as_slice());
}

#[test]
fn the_turn_order_cannot_be_set_before_the_battle_starts() {
    let mut battle: Battle = Battle::new(
        Edition::Srd52.create_ruleset(),
        Box::new(GridBattlefield::new(GRID_COLUMNS, GRID_ROWS)),
        DiceRoller::preset(vec![]),
    );
    let ana_id: CombatantID = battle
        .add_combatant(
            SideID::new(HEROES),
            StatBlockBuilder::new("Ana").build(),
            cell(0, 0),
        )
        .unwrap();

    assert_eq!(
        battle.submit_dungeon_master_command(DungeonMasterCommand::SetTurnOrder {
            turn_order: vec![TurnSlot::single(ana_id)]
        }),
        Err(RuleViolation::BattleNotStarted)
    );
}
