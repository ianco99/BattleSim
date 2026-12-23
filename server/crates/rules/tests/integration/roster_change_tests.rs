use crate::fixtures::StatBlockBuilder;
use rules::attacks::DamageType;
use rules::battlefields::{GridBattlefield, Position};
use rules::combat::{
    Battle, BattleEvent, BattlePhase, DungeonMasterCommand, Intent, RuleViolation, TurnSlot,
};
use rules::combatants::{CombatantID, SideID, StatBlock};
use rules::dice::DiceRoller;
use rules::rulesets::Edition;

const HEROES: u32 = 0;
const MONSTERS: u32 = 1;

fn cell(column: u32, row: u32) -> Position {
    GridBattlefield::position_of_cell(column, row)
}

fn plain(name: &str) -> StatBlock {
    StatBlockBuilder::new(name).hit_points(30).build()
}

struct Encounter {
    battle: Battle,
    ana_id: CombatantID,
    goblin_id: CombatantID,
}

impl Encounter {
    fn prepare(dice: &[u32]) -> Encounter {
        let mut battle: Battle = Battle::new(
            Edition::Srd52.create_ruleset(),
            Box::new(GridBattlefield::new(20, 20)),
            DiceRoller::preset(dice.to_vec()),
        );
        let ana_id: CombatantID = battle
            .add_combatant(SideID::new(HEROES), plain("Ana"), cell(0, 0))
            .unwrap();
        let goblin_id: CombatantID = battle
            .add_combatant(SideID::new(MONSTERS), plain("Goblin"), cell(5, 0))
            .unwrap();
        Encounter {
            battle,
            ana_id,
            goblin_id,
        }
    }

    fn start(dice: &[u32]) -> Encounter {
        let mut encounter: Encounter = Encounter::prepare(dice);
        encounter.battle.start().unwrap();
        encounter
    }

    fn join(&mut self, name: &str, side: u32, column: u32) -> CombatantID {
        self.battle
            .add_combatant(SideID::new(side), plain(name), cell(column, 5))
            .unwrap()
    }

    fn remove(&mut self, combatant_id: CombatantID) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle
            .submit_dungeon_master_command(DungeonMasterCommand::RemoveCombatant { combatant_id })
    }

    fn order(&self) -> Vec<CombatantID> {
        let mut order: Vec<CombatantID> = Vec::new();
        for turn_slot in self.battle.turn_order() {
            order.extend_from_slice(turn_slot.combatant_ids());
        }
        order
    }
}

#[test]
fn a_newcomer_with_a_lower_initiative_acts_later_in_the_same_round() {
    let mut encounter: Encounter = Encounter::start(&[15, 5, 10]);
    let wolf_id: CombatantID = encounter.join("Wolf", MONSTERS, 5);
    assert_eq!(
        encounter.order(),
        vec![encounter.ana_id, wolf_id, encounter.goblin_id]
    );

    encounter
        .battle
        .submit(Intent::EndTurn {
            combatant_id: encounter.ana_id,
        })
        .unwrap();
    assert_eq!(encounter.battle.round(), 1);
    assert_eq!(encounter.battle.active_turns()[0].combatant_id(), wolf_id);
}

#[test]
fn a_newcomer_with_a_higher_initiative_waits_for_the_next_round() {
    let mut encounter: Encounter = Encounter::start(&[15, 5, 20]);
    let wolf_id: CombatantID = encounter.join("Wolf", MONSTERS, 5);
    assert_eq!(encounter.order()[0], wolf_id);
    assert_eq!(encounter.battle.current_slot_index(), 1);

    for combatant_id in [encounter.ana_id, encounter.goblin_id] {
        encounter
            .battle
            .submit(Intent::EndTurn { combatant_id })
            .unwrap();
    }
    assert_eq!(encounter.battle.round(), 2);
    assert_eq!(encounter.battle.active_turns()[0].combatant_id(), wolf_id);
}

#[test]
fn a_combatant_removed_before_the_battle_never_rolls_initiative() {
    let mut encounter: Encounter = Encounter::prepare(&[15, 5]);
    let wolf_id: CombatantID = encounter.join("Wolf", MONSTERS, 5);
    encounter.remove(wolf_id).unwrap();
    assert!(encounter.battle.combatant(wolf_id).is_none());
    encounter.battle.start().unwrap();
    assert_eq!(
        encounter.order(),
        vec![encounter.ana_id, encounter.goblin_id]
    );
}

#[test]
fn removing_the_active_combatant_passes_the_turn_on() {
    let mut encounter: Encounter = Encounter::start(&[15, 5, 10]);
    let bo_id: CombatantID = encounter.join("Bo", HEROES, 3);
    encounter.remove(encounter.ana_id).unwrap();

    assert_eq!(encounter.order(), vec![bo_id, encounter.goblin_id]);
    assert_eq!(encounter.battle.current_slot_index(), 0);
    assert_eq!(encounter.battle.active_turns()[0].combatant_id(), bo_id);
    assert!(
        encounter
            .battle
            .combatant(encounter.ana_id)
            .unwrap()
            .has_left()
    );
    assert_eq!(
        encounter.remove(encounter.ana_id),
        Err(RuleViolation::UnknownCombatant {
            combatant_id: encounter.ana_id
        })
    );

    encounter
        .battle
        .submit(Intent::EndTurn {
            combatant_id: bo_id,
        })
        .unwrap();
    encounter
        .battle
        .submit(Intent::EndTurn {
            combatant_id: encounter.goblin_id,
        })
        .unwrap();
    assert_eq!(encounter.battle.round(), 2);
    assert_eq!(encounter.battle.active_turns()[0].combatant_id(), bo_id);
}

#[test]
fn the_turn_order_can_be_set_after_someone_left() {
    let mut encounter: Encounter = Encounter::start(&[15, 5, 10]);
    let bo_id: CombatantID = encounter.join("Bo", HEROES, 3);
    encounter.remove(bo_id).unwrap();
    encounter
        .battle
        .submit_dungeon_master_command(DungeonMasterCommand::SetTurnOrder {
            turn_order: vec![
                TurnSlot::single(encounter.goblin_id),
                TurnSlot::single(encounter.ana_id),
            ],
        })
        .unwrap();
    assert_eq!(encounter.battle.current_slot_index(), 1);
}

#[test]
fn removing_the_last_enemy_ends_the_battle() {
    let mut encounter: Encounter = Encounter::start(&[15, 5, 10]);
    encounter.remove(encounter.goblin_id).unwrap();
    assert_eq!(
        encounter.battle.phase(),
        BattlePhase::Ended {
            winning_side_id: Some(SideID::new(HEROES))
        }
    );
}

#[test]
fn a_combatant_can_join_after_the_battle_ended() {
    let mut encounter: Encounter = Encounter::start(&[15, 5, 10]);
    encounter.remove(encounter.goblin_id).unwrap();
    let wolf_id: CombatantID = encounter.join("Wolf", MONSTERS, 5);
    assert_eq!(encounter.order(), vec![encounter.ana_id, wolf_id]);
    assert!(encounter.battle.active_turns().is_empty());
}

#[test]
fn the_dungeon_master_can_end_a_battle_without_a_winner() {
    let mut encounter: Encounter = Encounter::start(&[15, 5]);
    encounter
        .battle
        .submit_dungeon_master_command(DungeonMasterCommand::EndBattle)
        .unwrap();
    assert_eq!(
        encounter.battle.phase(),
        BattlePhase::Ended {
            winning_side_id: None
        }
    );
}

#[test]
fn a_replay_repeats_joining_and_leaving() {
    let mut encounter: Encounter = Encounter::start(&[15, 5, 10]);
    let bo_id: CombatantID = encounter.join("Bo", HEROES, 3);
    encounter.remove(encounter.ana_id).unwrap();
    let replayed: Battle = Battle::replay(
        Edition::Srd52.create_ruleset(),
        Box::new(GridBattlefield::new(20, 20)),
        DiceRoller::preset(Vec::new()),
        encounter.battle.event_log(),
    );
    assert_eq!(replayed.turn_order(), encounter.battle.turn_order());
    assert_eq!(replayed.awaited_combatant_ids(), vec![bo_id]);
    for combatant in encounter.battle.combatants() {
        assert_eq!(replayed.combatant(combatant.id()), Some(combatant));
    }
}

#[test]
fn a_description_for_the_other_side_leaves_out_the_hit_points() {
    let mut encounter: Encounter = Encounter::start(&[15, 5]);
    let events: Vec<BattleEvent> = encounter
        .battle
        .submit_dungeon_master_command(DungeonMasterCommand::DealDamage {
            combatant_id: encounter.goblin_id,
            amount: 7,
            damage_type: DamageType::Fire,
        })
        .unwrap();
    assert_eq!(
        events[0].describe(&encounter.battle),
        "Goblin takes 7 fire damage, 23 HP left"
    );
    assert_eq!(
        events[0].describe_without_hit_points(&encounter.battle),
        "Goblin takes 7 fire damage"
    );
    assert_eq!(
        events[0].involved_combatant_ids(),
        vec![encounter.goblin_id]
    );
}
