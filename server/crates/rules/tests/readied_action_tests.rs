mod fixtures;

use fixtures::StatBlockBuilder;
use rules::actions::{ReadiedAction, ReadiedResponse};
use rules::battlefields::{GridBattlefield, Position};
use rules::combat::{Battle, BattleEvent, DungeonMasterCommand, Intent, RuleViolation};
use rules::combatants::{Combatant, CombatantID, SideID};
use rules::conditions::Condition;
use rules::dice::DiceRoller;
use rules::rulesets::Edition;

const GRID_COLUMNS: u32 = 20;
const GRID_ROWS: u32 = 20;
const HEROES: u32 = 0;
const MONSTERS: u32 = 1;
const HIT_POINTS: u32 = 50;

fn cell(column: u32, row: u32) -> Position {
    GridBattlefield::position_of_cell(column, row)
}

struct Ambush {
    battle: Battle,
    guard_id: CombatantID,
    raider_id: CombatantID,
}

impl Ambush {
    fn start(extra_die_results: Vec<u32>) -> Ambush {
        let mut die_results: Vec<u32> = vec![20, 1];
        die_results.extend(extra_die_results);
        let mut battle: Battle = Battle::new(
            Edition::Srd52.create_ruleset(),
            Box::new(GridBattlefield::new(GRID_COLUMNS, GRID_ROWS)),
            DiceRoller::preset(die_results),
        );
        let guard_id: CombatantID = battle
            .add_combatant(
                SideID::new(HEROES),
                StatBlockBuilder::new("Guard")
                    .hit_points(HIT_POINTS)
                    .build(),
                cell(5, 5),
            )
            .unwrap();
        let raider_id: CombatantID = battle
            .add_combatant(
                SideID::new(MONSTERS),
                StatBlockBuilder::new("Raider")
                    .hit_points(HIT_POINTS)
                    .build(),
                cell(6, 5),
            )
            .unwrap();
        battle.start().unwrap();
        Ambush {
            battle,
            guard_id,
            raider_id,
        }
    }

    fn start_with_readied(response: ReadiedResponse, extra_die_results: Vec<u32>) -> Ambush {
        let mut ambush: Ambush = Ambush::start(extra_die_results);
        ambush.ready(response).unwrap();
        ambush.end_turn(ambush.guard_id);
        ambush
    }

    fn ready(&mut self, response: ReadiedResponse) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::Ready {
            combatant_id: self.guard_id,
            readied_action: ReadiedAction {
                trigger: String::from("the raider speaks"),
                response,
            },
        })
    }

    fn trigger(&mut self) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle
            .submit_dungeon_master_command(DungeonMasterCommand::TriggerReadiedAction {
                combatant_id: self.guard_id,
            })
    }

    fn take_readied_attack(&mut self) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::TakeReadiedAttack {
            combatant_id: self.guard_id,
            target_id: self.raider_id,
        })
    }

    fn take_readied_move(
        &mut self,
        destination: Position,
    ) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::TakeReadiedMove {
            combatant_id: self.guard_id,
            waypoints: vec![destination],
        })
    }

    fn end_turn(&mut self, combatant_id: CombatantID) {
        self.battle
            .submit(Intent::EndTurn { combatant_id })
            .unwrap();
    }

    fn guard(&self) -> &Combatant {
        self.battle.combatant(self.guard_id).unwrap()
    }
}

const READIED_ATTACK: ReadiedResponse = ReadiedResponse::Attack { attack_index: 0 };

#[test]
fn a_readied_attack_waits_for_its_trigger_and_uses_the_reaction() {
    let mut ambush: Ambush = Ambush::start_with_readied(READIED_ATTACK, vec![15, 4]);
    assert_eq!(
        ambush.take_readied_attack(),
        Err(RuleViolation::NoReactionOffered {
            combatant_id: ambush.guard_id
        })
    );

    ambush.trigger().unwrap();
    assert_eq!(
        ambush.battle.submit(Intent::EndTurn {
            combatant_id: ambush.raider_id
        }),
        Err(RuleViolation::WaitingForReaction {
            reactor_id: ambush.guard_id
        })
    );

    ambush.take_readied_attack().unwrap();
    let raider: &Combatant = ambush.battle.combatant(ambush.raider_id).unwrap();
    assert_eq!(raider.hit_points().current(), HIT_POINTS - 7);
    assert!(ambush.guard().has_used_reaction());
    assert_eq!(ambush.guard().readied_action(), None);
    ambush.end_turn(ambush.raider_id);
}

#[test]
fn the_trigger_can_be_ignored_and_can_happen_again() {
    let mut ambush: Ambush = Ambush::start_with_readied(READIED_ATTACK, vec![]);
    ambush.trigger().unwrap();

    ambush
        .battle
        .submit(Intent::DeclineReaction {
            combatant_id: ambush.guard_id,
        })
        .unwrap();

    assert_eq!(ambush.battle.triggered_combatant_id(), None);
    assert!(!ambush.guard().has_used_reaction());
    assert!(ambush.trigger().is_ok());
}

#[test]
fn a_readied_action_that_never_happens_is_lost_at_the_next_turn() {
    let mut ambush: Ambush = Ambush::start_with_readied(READIED_ATTACK, vec![]);

    ambush.end_turn(ambush.raider_id);

    assert_eq!(ambush.guard().readied_action(), None);
    assert!(!ambush.battle.active_turns()[0].has_used_action());
}

#[test]
fn a_readied_move_goes_up_to_the_speed_and_provokes_opportunity_attacks() {
    let mut ambush: Ambush = Ambush::start_with_readied(ReadiedResponse::Move, vec![]);
    ambush.trigger().unwrap();
    assert_eq!(
        ambush.take_readied_attack(),
        Err(RuleViolation::DifferentActionReadied {
            combatant_id: ambush.guard_id
        })
    );
    assert_eq!(
        ambush.take_readied_move(cell(5, 12)),
        Err(RuleViolation::NotEnoughMovement {
            combatant_id: ambush.guard_id,
            movement_cost_in_feet: 35,
            remaining_movement_in_feet: 30
        })
    );

    ambush.take_readied_move(cell(5, 11)).unwrap();
    assert_eq!(ambush.guard().position(), cell(5, 6));
    ambush
        .battle
        .submit(Intent::DeclineReaction {
            combatant_id: ambush.raider_id,
        })
        .unwrap();

    assert_eq!(ambush.guard().position(), cell(5, 11));
    assert_eq!(
        ambush.battle.active_turns()[0].remaining_movement_in_feet(),
        30
    );
}

#[test]
fn a_trigger_needs_something_readied_and_a_reaction_to_spend() {
    let mut ambush: Ambush = Ambush::start(vec![]);
    let guard_id: CombatantID = ambush.guard_id;
    assert_eq!(
        ambush.trigger(),
        Err(RuleViolation::NothingReadied {
            combatant_id: guard_id
        })
    );

    ambush.ready(READIED_ATTACK).unwrap();
    assert_eq!(
        ambush.trigger(),
        Err(RuleViolation::StillTakingItsTurn {
            combatant_id: guard_id
        })
    );

    ambush.end_turn(guard_id);
    ambush
        .battle
        .submit_dungeon_master_command(DungeonMasterCommand::ApplyCondition {
            combatant_id: guard_id,
            condition: Condition::Stunned,
        })
        .unwrap();
    assert_eq!(
        ambush.trigger(),
        Err(RuleViolation::ReactionUnavailable {
            combatant_id: guard_id
        })
    );
}

#[test]
fn a_triggered_creature_that_is_stunned_loses_its_chance() {
    let mut ambush: Ambush = Ambush::start_with_readied(READIED_ATTACK, vec![]);
    ambush.trigger().unwrap();

    let events: Vec<BattleEvent> = ambush
        .battle
        .submit_dungeon_master_command(DungeonMasterCommand::ApplyCondition {
            combatant_id: ambush.guard_id,
            condition: Condition::Stunned,
        })
        .unwrap();

    assert!(events.contains(&BattleEvent::ReactionOfferWithdrawn {
        combatant_id: ambush.guard_id
    }));
    ambush.end_turn(ambush.raider_id);
}

#[test]
fn replaying_a_battle_restores_conditions_and_the_awaited_trigger() {
    let mut ambush: Ambush = Ambush::start_with_readied(READIED_ATTACK, vec![]);
    ambush
        .battle
        .submit_dungeon_master_command(DungeonMasterCommand::ApplyCondition {
            combatant_id: ambush.guard_id,
            condition: Condition::Poisoned,
        })
        .unwrap();
    ambush.trigger().unwrap();

    let replayed_battle: Battle = Battle::replay(
        Edition::Srd52.create_ruleset(),
        Box::new(GridBattlefield::new(GRID_COLUMNS, GRID_ROWS)),
        DiceRoller::preset(vec![]),
        ambush.battle.event_log(),
    );

    assert_eq!(
        replayed_battle.triggered_combatant_id(),
        Some(ambush.guard_id)
    );
    assert_eq!(
        replayed_battle.combatant(ambush.guard_id),
        Some(ambush.guard())
    );
}
