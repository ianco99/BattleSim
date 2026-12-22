mod fixtures;

use fixtures::StatBlockBuilder;
use rules::actions::ActionCost;
use rules::attacks::{AttackRange, DamageType};
use rules::battlefields::{GridBattlefield, Position};
use rules::combat::{
    Battle, BattleEvent, BattlePhase, DungeonMasterCommand, Intent, MoveStep, MovementSource,
    OpportunityAttackOffer, RuleViolation,
};
use rules::combatants::{CombatantID, LifeState, SideID, StatBlock};
use rules::dice::DiceRoller;
use rules::rulesets::Edition;

const GRID_COLUMNS: u32 = 20;
const GRID_ROWS: u32 = 20;
const HEROES: u32 = 0;
const MONSTERS: u32 = 1;
const RUNNER_MAXIMUM_HIT_POINTS: u32 = 20;
const GUARD_MAXIMUM_HIT_POINTS: u32 = 10;

fn cell(column: u32, row: u32) -> Position {
    GridBattlefield::position_of_cell(column, row)
}

fn guard_stat_block() -> StatBlock {
    StatBlockBuilder::new("Guard")
        .hit_points(GUARD_MAXIMUM_HIT_POINTS)
        .build()
}

struct Corridor {
    battle: Battle,
    runner_id: CombatantID,
    friend_id: CombatantID,
    guard_id: CombatantID,
    ogre_id: CombatantID,
}

impl Corridor {
    fn start(extra_die_results: Vec<u32>) -> Corridor {
        Corridor::start_with(guard_stat_block(), cell(15, 15), extra_die_results)
    }

    fn start_with(
        guard: StatBlock,
        ogre_position: Position,
        extra_die_results: Vec<u32>,
    ) -> Corridor {
        let mut die_results: Vec<u32> = vec![20, 10, 5, 1];
        die_results.extend(extra_die_results);

        let mut battle: Battle = Battle::new(
            Edition::Srd52.create_ruleset(),
            Box::new(GridBattlefield::new(GRID_COLUMNS, GRID_ROWS)),
            DiceRoller::preset(die_results),
        );
        let runner_id: CombatantID = battle
            .add_combatant(
                SideID::new(HEROES),
                StatBlockBuilder::new("Runner")
                    .hit_points(RUNNER_MAXIMUM_HIT_POINTS)
                    .makes_death_saving_throws()
                    .build(),
                cell(0, 1),
            )
            .unwrap();
        let friend_id: CombatantID = battle
            .add_combatant(
                SideID::new(HEROES),
                StatBlockBuilder::new("Friend").build(),
                cell(0, 2),
            )
            .unwrap();
        let guard_id: CombatantID = battle
            .add_combatant(SideID::new(MONSTERS), guard, cell(3, 0))
            .unwrap();
        let ogre_id: CombatantID = battle
            .add_combatant(
                SideID::new(MONSTERS),
                StatBlockBuilder::new("Ogre").hit_points(50).build(),
                ogre_position,
            )
            .unwrap();
        battle.start().unwrap();

        Corridor {
            battle,
            runner_id,
            friend_id,
            guard_id,
            ogre_id,
        }
    }

    fn move_runner_to(&mut self, destination: Position) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::Move {
            combatant_id: self.runner_id,
            waypoints: vec![destination],
        })
    }

    fn take_opportunity_attack(
        &mut self,
        combatant_id: CombatantID,
    ) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::TakeOpportunityAttack {
            combatant_id,
            attack_index: 0,
        })
    }

    fn decline_reaction(
        &mut self,
        combatant_id: CombatantID,
    ) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::DeclineReaction { combatant_id })
    }

    fn dash_runner(&mut self) {
        self.battle
            .submit(Intent::Dash {
                combatant_id: self.runner_id,
                action_cost: ActionCost::Action,
            })
            .unwrap();
    }

    fn end_turn(&mut self, combatant_id: CombatantID) {
        self.battle
            .submit(Intent::EndTurn { combatant_id })
            .unwrap();
    }

    fn command(&mut self, command: DungeonMasterCommand) -> Vec<BattleEvent> {
        self.battle.submit_dungeon_master_command(command).unwrap()
    }

    fn deal_damage(&mut self, combatant_id: CombatantID, amount: u32) -> Vec<BattleEvent> {
        self.command(DungeonMasterCommand::DealDamage {
            combatant_id,
            amount,
            damage_type: DamageType::Force,
        })
    }

    fn position_of(&self, combatant_id: CombatantID) -> Position {
        self.battle.combatant(combatant_id).unwrap().position()
    }

    fn runner_hit_points(&self) -> u32 {
        self.battle
            .combatant(self.runner_id)
            .unwrap()
            .hit_points()
            .current()
    }

    fn has_used_reaction(&self, combatant_id: CombatantID) -> bool {
        self.battle
            .combatant(combatant_id)
            .unwrap()
            .has_used_reaction()
    }

    fn reactor_ids(&self) -> Vec<CombatantID> {
        let mut reactor_ids: Vec<CombatantID> = Vec::new();
        if let Some(interrupted_move) = self.battle.interrupted_move() {
            for offer in interrupted_move.offers() {
                reactor_ids.push(offer.reactor_id());
            }
        }
        reactor_ids
    }
}

#[test]
fn leaving_an_enemys_reach_pauses_the_move_right_before_the_creature_leaves() {
    let mut corridor: Corridor = Corridor::start(vec![]);

    let events: Vec<BattleEvent> = corridor.move_runner_to(cell(6, 1)).unwrap();

    assert_eq!(
        events,
        vec![
            BattleEvent::CombatantMoved {
                combatant_id: corridor.runner_id,
                path: vec![cell(1, 1), cell(2, 1), cell(3, 1), cell(4, 1)],
                destination: cell(4, 1),
                movement_cost_in_feet: 20,
                remaining_movement_in_feet: 10,
            },
            BattleEvent::MoveInterrupted {
                combatant_id: corridor.runner_id,
                movement_source: MovementSource::Turn,
                remaining_steps: vec![MoveStep::new(cell(5, 1), 5), MoveStep::new(cell(6, 1), 5)],
                offers: vec![OpportunityAttackOffer::new(corridor.guard_id, vec![0])],
            }
        ]
    );
    assert_eq!(corridor.position_of(corridor.runner_id), cell(4, 1));
}

#[test]
fn moving_inside_an_enemys_reach_provokes_nothing() {
    let mut corridor: Corridor = Corridor::start(vec![]);

    corridor.move_runner_to(cell(4, 1)).unwrap();

    assert!(corridor.battle.interrupted_move().is_none());
    assert_eq!(corridor.position_of(corridor.runner_id), cell(4, 1));
}

#[test]
fn declining_keeps_the_reaction_and_lets_the_move_finish() {
    let mut corridor: Corridor = Corridor::start(vec![]);
    corridor.move_runner_to(cell(6, 1)).unwrap();

    let events: Vec<BattleEvent> = corridor.decline_reaction(corridor.guard_id).unwrap();

    assert_eq!(
        events,
        vec![
            BattleEvent::ReactionDeclined {
                combatant_id: corridor.guard_id
            },
            BattleEvent::MoveResumed {
                combatant_id: corridor.runner_id
            },
            BattleEvent::CombatantMoved {
                combatant_id: corridor.runner_id,
                path: vec![cell(5, 1), cell(6, 1)],
                destination: cell(6, 1),
                movement_cost_in_feet: 10,
                remaining_movement_in_feet: 0,
            }
        ]
    );
    assert!(corridor.battle.interrupted_move().is_none());
    assert!(!corridor.has_used_reaction(corridor.guard_id));
}

#[test]
fn an_opportunity_attack_uses_the_reaction_and_the_survivor_keeps_moving() {
    let mut corridor: Corridor = Corridor::start(vec![15, 4]);
    corridor.move_runner_to(cell(6, 1)).unwrap();

    corridor.take_opportunity_attack(corridor.guard_id).unwrap();

    assert_eq!(corridor.runner_hit_points(), RUNNER_MAXIMUM_HIT_POINTS - 7);
    assert!(corridor.has_used_reaction(corridor.guard_id));
    assert_eq!(corridor.position_of(corridor.runner_id), cell(6, 1));
    assert_eq!(corridor.battle.active_turns().len(), 1);
}

#[test]
fn a_missed_opportunity_attack_also_uses_the_reaction() {
    let mut corridor: Corridor = Corridor::start(vec![2]);
    corridor.move_runner_to(cell(6, 1)).unwrap();

    corridor.take_opportunity_attack(corridor.guard_id).unwrap();

    assert_eq!(corridor.runner_hit_points(), RUNNER_MAXIMUM_HIT_POINTS);
    assert!(corridor.has_used_reaction(corridor.guard_id));
    assert_eq!(corridor.position_of(corridor.runner_id), cell(6, 1));
}

#[test]
fn a_spent_reaction_is_not_offered_again_until_it_is_regained() {
    let mut corridor: Corridor = Corridor::start(vec![2, 2]);
    corridor.dash_runner();
    corridor.move_runner_to(cell(6, 1)).unwrap();
    corridor.take_opportunity_attack(corridor.guard_id).unwrap();

    corridor.move_runner_to(cell(0, 1)).unwrap();
    assert!(corridor.battle.interrupted_move().is_none());
    assert_eq!(corridor.position_of(corridor.runner_id), cell(0, 1));

    corridor.end_turn(corridor.runner_id);
    corridor.end_turn(corridor.friend_id);
    assert!(!corridor.has_used_reaction(corridor.guard_id));
    corridor.end_turn(corridor.guard_id);
    corridor.end_turn(corridor.ogre_id);

    corridor.move_runner_to(cell(6, 1)).unwrap();
    assert_eq!(corridor.reactor_ids(), vec![corridor.guard_id]);
}

#[test]
fn a_creature_dropped_by_an_opportunity_attack_stops_where_it_was_hit() {
    let mut corridor: Corridor = Corridor::start(vec![15, 4]);
    corridor.deal_damage(corridor.runner_id, RUNNER_MAXIMUM_HIT_POINTS - 5);
    corridor.move_runner_to(cell(6, 1)).unwrap();

    let events: Vec<BattleEvent> = corridor.take_opportunity_attack(corridor.guard_id).unwrap();

    assert!(events.contains(&BattleEvent::MoveStopped {
        combatant_id: corridor.runner_id
    }));
    assert_eq!(corridor.position_of(corridor.runner_id), cell(4, 1));
    assert!(corridor.battle.interrupted_move().is_none());
    assert_eq!(
        corridor.battle.active_turns()[0].combatant_id(),
        corridor.friend_id
    );
}

#[test]
fn everything_else_waits_until_the_reaction_is_answered() {
    let mut corridor: Corridor = Corridor::start(vec![]);
    corridor.move_runner_to(cell(6, 1)).unwrap();
    let event_count_before: usize = corridor.battle.event_log().len();
    let waiting_for_guard: RuleViolation = RuleViolation::WaitingForReaction {
        reactor_id: corridor.guard_id,
    };

    assert_eq!(
        corridor.battle.submit(Intent::EndTurn {
            combatant_id: corridor.runner_id
        }),
        Err(waiting_for_guard)
    );
    assert_eq!(
        corridor.move_runner_to(cell(4, 2)),
        Err(RuleViolation::WaitingForReaction {
            reactor_id: corridor.guard_id
        })
    );
    assert_eq!(corridor.battle.event_log().len(), event_count_before);
}

#[test]
fn only_an_offered_reaction_can_be_taken_or_declined() {
    let mut corridor: Corridor = Corridor::start(vec![]);

    assert_eq!(
        corridor.take_opportunity_attack(corridor.guard_id),
        Err(RuleViolation::NoReactionOffered {
            combatant_id: corridor.guard_id
        })
    );

    corridor.move_runner_to(cell(6, 1)).unwrap();

    assert_eq!(
        corridor.decline_reaction(corridor.ogre_id),
        Err(RuleViolation::NoReactionOffered {
            combatant_id: corridor.ogre_id
        })
    );
    assert_eq!(
        corridor.battle.submit(Intent::TakeOpportunityAttack {
            combatant_id: corridor.guard_id,
            attack_index: 3
        }),
        Err(RuleViolation::AttackNotOffered {
            combatant_id: corridor.guard_id,
            attack_index: 3
        })
    );
}

#[test]
fn disengaging_prevents_opportunity_attacks_for_the_rest_of_the_turn() {
    let mut corridor: Corridor = Corridor::start(vec![]);
    corridor
        .battle
        .submit(Intent::Disengage {
            combatant_id: corridor.runner_id,
            action_cost: ActionCost::Action,
        })
        .unwrap();

    corridor.move_runner_to(cell(6, 1)).unwrap();

    assert_eq!(corridor.position_of(corridor.runner_id), cell(6, 1));
    assert!(corridor.battle.active_turns()[0].has_used_action());
}

#[test]
fn a_creature_that_cannot_act_makes_no_opportunity_attacks() {
    let mut corridor: Corridor = Corridor::start_with(
        StatBlockBuilder::new("Guard")
            .hit_points(GUARD_MAXIMUM_HIT_POINTS)
            .makes_death_saving_throws()
            .build(),
        cell(15, 15),
        vec![],
    );
    corridor.deal_damage(corridor.guard_id, GUARD_MAXIMUM_HIT_POINTS);

    corridor.move_runner_to(cell(6, 1)).unwrap();

    assert_eq!(corridor.position_of(corridor.runner_id), cell(6, 1));
}

#[test]
fn a_ranged_weapon_threatens_nobody() {
    let mut corridor: Corridor = Corridor::start_with(
        StatBlockBuilder::new("Archer")
            .attack_range(AttackRange::Ranged {
                normal_range_in_feet: 80,
                long_range_in_feet: 320,
            })
            .build(),
        cell(15, 15),
        vec![],
    );

    corridor.move_runner_to(cell(6, 1)).unwrap();

    assert_eq!(corridor.position_of(corridor.runner_id), cell(6, 1));
}

#[test]
fn each_melee_attack_is_offered_when_its_own_reach_is_left() {
    let mut corridor: Corridor = Corridor::start_with(
        StatBlockBuilder::new("Pikeman")
            .additional_attack("Pike", AttackRange::Melee { reach_in_feet: 10 })
            .build(),
        cell(15, 15),
        vec![],
    );

    corridor.move_runner_to(cell(6, 1)).unwrap();
    assert_eq!(corridor.position_of(corridor.runner_id), cell(4, 1));
    assert_eq!(
        corridor.battle.interrupted_move().unwrap().offers(),
        &[OpportunityAttackOffer::new(corridor.guard_id, vec![0])]
    );

    corridor.decline_reaction(corridor.guard_id).unwrap();
    assert_eq!(corridor.position_of(corridor.runner_id), cell(5, 1));
    assert_eq!(
        corridor.battle.interrupted_move().unwrap().offers(),
        &[OpportunityAttackOffer::new(corridor.guard_id, vec![1])]
    );

    corridor.decline_reaction(corridor.guard_id).unwrap();
    assert_eq!(corridor.position_of(corridor.runner_id), cell(6, 1));
}

#[test]
fn the_move_waits_for_every_enemy_whose_reach_is_left() {
    let mut corridor: Corridor = Corridor::start_with(guard_stat_block(), cell(3, 2), vec![15, 4]);
    corridor.move_runner_to(cell(6, 1)).unwrap();
    assert_eq!(
        corridor.reactor_ids(),
        vec![corridor.guard_id, corridor.ogre_id]
    );

    corridor.take_opportunity_attack(corridor.ogre_id).unwrap();
    assert_eq!(corridor.reactor_ids(), vec![corridor.guard_id]);
    assert_eq!(corridor.position_of(corridor.runner_id), cell(4, 1));

    corridor.decline_reaction(corridor.guard_id).unwrap();
    assert_eq!(corridor.position_of(corridor.runner_id), cell(6, 1));
}

#[test]
fn once_the_mover_drops_the_other_enemies_lose_their_chance() {
    let mut corridor: Corridor = Corridor::start_with(guard_stat_block(), cell(3, 2), vec![15, 4]);
    corridor.deal_damage(corridor.runner_id, RUNNER_MAXIMUM_HIT_POINTS - 5);
    corridor.move_runner_to(cell(6, 1)).unwrap();

    corridor.take_opportunity_attack(corridor.ogre_id).unwrap();

    assert_eq!(
        corridor
            .battle
            .combatant(corridor.runner_id)
            .unwrap()
            .life_state(),
        LifeState::Dying {
            successes: 0,
            failures: 0
        }
    );
    assert!(corridor.battle.interrupted_move().is_none());
    assert!(!corridor.has_used_reaction(corridor.guard_id));
}

#[test]
fn an_enemy_dropped_during_the_pause_loses_its_reaction_and_the_move_finishes() {
    let mut corridor: Corridor = Corridor::start(vec![]);
    corridor.move_runner_to(cell(6, 1)).unwrap();

    let events: Vec<BattleEvent> =
        corridor.deal_damage(corridor.guard_id, GUARD_MAXIMUM_HIT_POINTS);

    assert!(events.contains(&BattleEvent::ReactionOfferWithdrawn {
        combatant_id: corridor.guard_id
    }));
    assert_eq!(corridor.position_of(corridor.runner_id), cell(6, 1));
}

#[test]
fn placing_the_mover_during_the_pause_cancels_the_rest_of_its_move() {
    let mut corridor: Corridor = Corridor::start(vec![]);
    corridor.move_runner_to(cell(6, 1)).unwrap();

    corridor.command(DungeonMasterCommand::PlaceCombatant {
        combatant_id: corridor.runner_id,
        position: cell(10, 10),
    });

    assert!(corridor.battle.interrupted_move().is_none());
    assert_eq!(corridor.position_of(corridor.runner_id), cell(10, 10));
    assert_eq!(
        corridor.battle.active_turns()[0].remaining_movement_in_feet(),
        10
    );
}

#[test]
fn a_move_whose_path_was_blocked_during_the_pause_stops() {
    let mut corridor: Corridor = Corridor::start(vec![]);
    corridor.move_runner_to(cell(6, 1)).unwrap();
    corridor.command(DungeonMasterCommand::PlaceCombatant {
        combatant_id: corridor.ogre_id,
        position: cell(5, 1),
    });

    let events: Vec<BattleEvent> = corridor.decline_reaction(corridor.guard_id).unwrap();

    assert_eq!(
        events.last(),
        Some(&BattleEvent::MoveStopped {
            combatant_id: corridor.runner_id
        })
    );
    assert_eq!(corridor.position_of(corridor.runner_id), cell(4, 1));
    assert_eq!(
        corridor.battle.active_turns()[0].remaining_movement_in_feet(),
        10
    );
}

#[test]
fn being_placed_by_the_dungeon_master_provokes_nothing() {
    let mut corridor: Corridor = Corridor::start(vec![]);
    corridor.move_runner_to(cell(4, 1)).unwrap();

    corridor.command(DungeonMasterCommand::PlaceCombatant {
        combatant_id: corridor.runner_id,
        position: cell(10, 10),
    });

    assert!(corridor.battle.interrupted_move().is_none());
}

#[test]
fn an_opportunity_attack_can_end_the_battle() {
    let mut corridor: Corridor = Corridor::start(vec![15, 4]);
    corridor.deal_damage(corridor.friend_id, 10);
    corridor.deal_damage(corridor.runner_id, RUNNER_MAXIMUM_HIT_POINTS - 5);
    corridor.move_runner_to(cell(6, 1)).unwrap();

    corridor.take_opportunity_attack(corridor.guard_id).unwrap();

    assert_eq!(
        corridor.battle.phase(),
        BattlePhase::Ended {
            winning_side_id: Some(SideID::new(MONSTERS))
        }
    );
    assert!(corridor.battle.interrupted_move().is_none());
}

#[test]
fn replaying_a_battle_during_the_pause_restores_the_pending_reactions() {
    let mut corridor: Corridor = Corridor::start(vec![]);
    corridor.move_runner_to(cell(6, 1)).unwrap();

    let mut replayed_battle: Battle = Battle::replay(
        Edition::Srd52.create_ruleset(),
        Box::new(GridBattlefield::new(GRID_COLUMNS, GRID_ROWS)),
        DiceRoller::preset(vec![]),
        corridor.battle.event_log(),
    );
    assert_eq!(
        replayed_battle.interrupted_move(),
        corridor.battle.interrupted_move()
    );

    replayed_battle
        .submit(Intent::DeclineReaction {
            combatant_id: corridor.guard_id,
        })
        .unwrap();
    assert_eq!(
        replayed_battle
            .combatant(corridor.runner_id)
            .unwrap()
            .position(),
        cell(6, 1)
    );
}
