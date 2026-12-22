mod fixtures;

use fixtures::StatBlockBuilder;
use rules::actions::{ActionCost, BasicAction};
use rules::attacks::{AttackOutcome, AttackRange, DamageAdjustment, DamagePart, DamageType};
use rules::battlefields::{GridBattlefield, Position};
use rules::combat::{
    Battle, BattleEvent, BattlePhase, DungeonMasterCommand, Intent, RuleViolation,
};
use rules::combatants::{Combatant, CombatantID, LifeState, SideID};
use rules::conditions::{ActiveConditions, Condition};
use rules::dice::{AdvantageState, D20Roll, DiceRoller};
use rules::rulesets::Edition;

const GRID_COLUMNS: u32 = 20;
const GRID_ROWS: u32 = 20;
const HEROES: u32 = 0;
const MONSTERS: u32 = 1;
const HIT_POINTS: u32 = 50;
const MELEE_ATTACK: usize = 0;
const RANGED_ATTACK: usize = 1;
const MISSING_ROLL: u32 = 2;

fn cell(column: u32, row: u32) -> Position {
    GridBattlefield::position_of_cell(column, row)
}

struct Arena {
    battle: Battle,
    hero_id: CombatantID,
    friend_id: CombatantID,
    monster_id: CombatantID,
}

impl Arena {
    fn set_up(edition: Edition, monster_position: Position, die_results: Vec<u32>) -> Arena {
        let mut battle: Battle = Battle::new(
            edition.create_ruleset(),
            Box::new(GridBattlefield::new(GRID_COLUMNS, GRID_ROWS)),
            DiceRoller::preset(die_results),
        );
        let bow_range: AttackRange = AttackRange::Ranged {
            normal_range_in_feet: 80,
            long_range_in_feet: 320,
        };
        let hero_id: CombatantID = battle
            .add_combatant(
                SideID::new(HEROES),
                StatBlockBuilder::new("Hero")
                    .hit_points(HIT_POINTS)
                    .makes_death_saving_throws()
                    .additional_attack("Bow", bow_range)
                    .bonus_action_option(BasicAction::Dash)
                    .build(),
                cell(5, 5),
            )
            .unwrap();
        let friend_id: CombatantID = battle
            .add_combatant(
                SideID::new(HEROES),
                StatBlockBuilder::new("Friend")
                    .hit_points(HIT_POINTS)
                    .build(),
                cell(0, 19),
            )
            .unwrap();
        let monster_id: CombatantID = battle
            .add_combatant(
                SideID::new(MONSTERS),
                StatBlockBuilder::new("Monster")
                    .hit_points(HIT_POINTS)
                    .build(),
                monster_position,
            )
            .unwrap();

        Arena {
            battle,
            hero_id,
            friend_id,
            monster_id,
        }
    }

    fn start(edition: Edition, monster_position: Position, extra_die_results: Vec<u32>) -> Arena {
        let mut die_results: Vec<u32> = vec![20, 10, 1];
        die_results.extend(extra_die_results);
        let mut arena: Arena = Arena::set_up(edition, monster_position, die_results);
        arena.battle.start().unwrap();
        arena
    }

    fn start_adjacent(edition: Edition, extra_die_results: Vec<u32>) -> Arena {
        Arena::start(edition, cell(6, 5), extra_die_results)
    }

    fn command(
        &mut self,
        command: DungeonMasterCommand,
    ) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit_dungeon_master_command(command)
    }

    fn apply(&mut self, combatant_id: CombatantID, condition: Condition) -> Vec<BattleEvent> {
        self.command(DungeonMasterCommand::ApplyCondition {
            combatant_id,
            condition,
        })
        .unwrap()
    }

    fn remove(&mut self, combatant_id: CombatantID, condition: Condition) -> Vec<BattleEvent> {
        self.command(DungeonMasterCommand::RemoveCondition {
            combatant_id,
            condition,
        })
        .unwrap()
    }

    fn deal_damage(&mut self, combatant_id: CombatantID, amount: u32) -> Vec<BattleEvent> {
        self.command(DungeonMasterCommand::DealDamage {
            combatant_id,
            amount,
            damage_type: DamageType::Fire,
        })
        .unwrap()
    }

    fn move_hero_to(&mut self, destination: Position) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::Move {
            combatant_id: self.hero_id,
            waypoints: vec![destination],
        })
    }

    fn hero_attacks(&mut self, attack_index: usize) -> (D20Roll, AttackOutcome) {
        let events: Vec<BattleEvent> = self
            .battle
            .submit(Intent::Attack {
                attacker_id: self.hero_id,
                target_id: self.monster_id,
                attack_index,
            })
            .unwrap();
        for event in events {
            if let BattleEvent::AttackRolled {
                attack_roll,
                outcome,
                ..
            } = event
            {
                return (attack_roll, outcome);
            }
        }
        panic!("the attack was not rolled");
    }

    fn remaining_movement(&self) -> u32 {
        self.battle.active_turns()[0].remaining_movement_in_feet()
    }

    fn combatant(&self, combatant_id: CombatantID) -> &Combatant {
        self.battle.combatant(combatant_id).unwrap()
    }

    fn has(&self, combatant_id: CombatantID, condition: Condition) -> bool {
        self.combatant(combatant_id).conditions().has(condition)
    }
}

fn advantage_against(edition: Edition, condition: Condition) -> AdvantageState {
    let mut arena: Arena = Arena::start_adjacent(edition, vec![MISSING_ROLL; 2]);
    arena.apply(arena.monster_id, condition);
    arena.hero_attacks(MELEE_ATTACK).0.advantage_state()
}

fn advantage_with(edition: Edition, condition: Condition) -> AdvantageState {
    let mut arena: Arena = Arena::start_adjacent(edition, vec![MISSING_ROLL; 2]);
    arena.apply(arena.hero_id, condition);
    arena.hero_attacks(MELEE_ATTACK).0.advantage_state()
}

#[test]
fn conditions_on_the_target_change_nearby_attacks_in_both_editions() {
    let hero_id: CombatantID = CombatantID::new(0);
    let expected_state_per_condition: [(Condition, AdvantageState); 14] = [
        (Condition::Blinded, AdvantageState::Advantage),
        (
            Condition::Charmed {
                charmer_id: hero_id,
            },
            AdvantageState::Normal,
        ),
        (Condition::Deafened, AdvantageState::Normal),
        (
            Condition::Frightened { source_id: hero_id },
            AdvantageState::Normal,
        ),
        (
            Condition::Grappled {
                grappler_id: hero_id,
            },
            AdvantageState::Normal,
        ),
        (Condition::Incapacitated, AdvantageState::Normal),
        (Condition::Invisible, AdvantageState::Disadvantage),
        (Condition::Paralyzed, AdvantageState::Advantage),
        (Condition::Petrified, AdvantageState::Advantage),
        (Condition::Poisoned, AdvantageState::Normal),
        (Condition::Prone, AdvantageState::Advantage),
        (Condition::Restrained, AdvantageState::Advantage),
        (Condition::Stunned, AdvantageState::Advantage),
        (Condition::Unconscious, AdvantageState::Advantage),
    ];

    for edition in [Edition::Srd51, Edition::Srd52] {
        for (condition, expected_state) in expected_state_per_condition {
            assert_eq!(
                advantage_against(edition, condition),
                expected_state,
                "attacking someone {condition} under {edition}"
            );
        }
    }
}

#[test]
fn conditions_on_the_attacker_change_its_attacks_in_both_editions() {
    let monster_id: CombatantID = CombatantID::new(2);
    let expected_state_per_condition: [(Condition, AdvantageState); 8] = [
        (Condition::Blinded, AdvantageState::Disadvantage),
        (Condition::Deafened, AdvantageState::Normal),
        (
            Condition::Frightened {
                source_id: monster_id,
            },
            AdvantageState::Disadvantage,
        ),
        (
            Condition::Grappled {
                grappler_id: monster_id,
            },
            AdvantageState::Normal,
        ),
        (Condition::Invisible, AdvantageState::Advantage),
        (Condition::Poisoned, AdvantageState::Disadvantage),
        (Condition::Prone, AdvantageState::Disadvantage),
        (Condition::Restrained, AdvantageState::Disadvantage),
    ];

    for edition in [Edition::Srd51, Edition::Srd52] {
        for (condition, expected_state) in expected_state_per_condition {
            assert_eq!(
                advantage_with(edition, condition),
                expected_state,
                "attacking while {condition} under {edition}"
            );
        }
    }
}

#[test]
fn only_2024_makes_it_harder_for_the_grappled_to_attack_someone_else() {
    let grappled_by_a_bystander: Condition = Condition::Grappled {
        grappler_id: CombatantID::new(1),
    };

    assert_eq!(
        advantage_with(Edition::Srd51, grappled_by_a_bystander),
        AdvantageState::Normal
    );
    assert_eq!(
        advantage_with(Edition::Srd52, grappled_by_a_bystander),
        AdvantageState::Disadvantage
    );
}

#[test]
fn a_prone_target_is_harder_to_hit_from_afar() {
    let mut arena: Arena = Arena::start(Edition::Srd52, cell(9, 5), vec![MISSING_ROLL; 2]);
    arena.apply(arena.monster_id, Condition::Prone);

    let (attack_roll, _): (D20Roll, AttackOutcome) = arena.hero_attacks(RANGED_ATTACK);

    assert_eq!(attack_roll.advantage_state(), AdvantageState::Disadvantage);
}

#[test]
fn advantage_and_disadvantage_cancel_out_however_many_there_are() {
    let mut arena: Arena = Arena::start_adjacent(Edition::Srd52, vec![MISSING_ROLL]);
    arena.apply(arena.monster_id, Condition::Restrained);
    arena.apply(arena.monster_id, Condition::Stunned);
    arena.apply(arena.hero_id, Condition::Poisoned);

    let (attack_roll, _): (D20Roll, AttackOutcome) = arena.hero_attacks(MELEE_ATTACK);

    assert_eq!(attack_roll.advantage_state(), AdvantageState::Normal);
}

#[test]
fn a_nearby_enemy_only_hampers_ranged_attacks_if_it_can_see_and_act() {
    for (condition, expected_state) in [
        (Condition::Deafened, AdvantageState::Disadvantage),
        (Condition::Incapacitated, AdvantageState::Normal),
        (Condition::Blinded, AdvantageState::Advantage),
    ] {
        let mut arena: Arena = Arena::start_adjacent(Edition::Srd52, vec![MISSING_ROLL; 2]);
        arena.apply(arena.monster_id, condition);

        let (attack_roll, _): (D20Roll, AttackOutcome) = arena.hero_attacks(RANGED_ATTACK);

        assert_eq!(
            attack_roll.advantage_state(),
            expected_state,
            "shooting next to someone {condition}"
        );
    }
}

#[test]
fn hits_on_the_helpless_are_critical_only_from_within_five_feet() {
    for (condition, far_die_results) in [
        (Condition::Paralyzed, vec![15, MISSING_ROLL, 1]),
        (Condition::Unconscious, vec![15, 1]),
    ] {
        let mut near_arena: Arena =
            Arena::start_adjacent(Edition::Srd52, vec![15, MISSING_ROLL, 1, 1]);
        near_arena.apply(near_arena.monster_id, condition);
        assert_eq!(
            near_arena.hero_attacks(MELEE_ATTACK).1,
            AttackOutcome::CriticalHit
        );

        let mut far_arena: Arena = Arena::start(Edition::Srd52, cell(9, 5), far_die_results);
        far_arena.apply(far_arena.monster_id, condition);
        assert_eq!(far_arena.hero_attacks(RANGED_ATTACK).1, AttackOutcome::Hit);
    }
}

#[test]
fn a_petrified_creature_takes_half_damage_from_attacks() {
    let mut arena: Arena = Arena::start_adjacent(Edition::Srd52, vec![15, MISSING_ROLL, 4]);
    arena.apply(arena.monster_id, Condition::Petrified);

    arena.hero_attacks(MELEE_ATTACK);

    assert!(
        arena
            .battle
            .event_log()
            .iter()
            .any(|event: &BattleEvent| matches!(
                event,
                BattleEvent::DamageDealt { damage_parts, amount: 3, .. }
                    if damage_parts[0].adjustment == DamageAdjustment::Halved
            ))
    );
    assert_eq!(
        arena.combatant(arena.monster_id).hit_points().current(),
        HIT_POINTS - 3
    );
}

#[test]
fn a_petrified_creature_takes_exactly_the_damage_the_dungeon_master_types() {
    let mut arena: Arena = Arena::start_adjacent(Edition::Srd52, vec![]);
    arena.apply(arena.monster_id, Condition::Petrified);

    let events: Vec<BattleEvent> = arena.deal_damage(arena.monster_id, 15);

    assert_eq!(
        events,
        vec![BattleEvent::DamageDealt {
            target_id: arena.monster_id,
            damage_parts: vec![DamagePart {
                damage_type: DamageType::Fire,
                damage_roll: None,
                is_halved_by_saving_throw: false,
                adjustment: DamageAdjustment::Unchanged,
                amount: 15,
            }],
            amount: 15,
            remaining_hit_points: HIT_POINTS - 15,
            remaining_temporary_hit_points: 0,
        }]
    );
}

#[test]
fn a_petrified_creature_cannot_be_poisoned() {
    let mut arena: Arena = Arena::start_adjacent(Edition::Srd52, vec![]);
    arena.apply(arena.monster_id, Condition::Petrified);

    assert_eq!(
        arena.command(DungeonMasterCommand::ApplyCondition {
            combatant_id: arena.monster_id,
            condition: Condition::Poisoned
        }),
        Err(RuleViolation::ImmuneToCondition {
            combatant_id: arena.monster_id,
            condition: Condition::Poisoned
        })
    );
}

#[test]
fn an_incapacitated_creature_can_take_neither_actions_nor_bonus_actions() {
    let mut arena: Arena = Arena::start_adjacent(Edition::Srd52, vec![]);
    arena.apply(arena.hero_id, Condition::Incapacitated);
    let expected_error: Result<Vec<BattleEvent>, RuleViolation> =
        Err(RuleViolation::Incapacitated {
            combatant_id: arena.hero_id,
        });

    assert_eq!(
        arena.battle.submit(Intent::Attack {
            attacker_id: arena.hero_id,
            target_id: arena.monster_id,
            attack_index: MELEE_ATTACK
        }),
        expected_error
    );
    for action_cost in [ActionCost::Action, ActionCost::BonusAction] {
        assert_eq!(
            arena.battle.submit(Intent::Dash {
                combatant_id: arena.hero_id,
                action_cost
            }),
            expected_error
        );
    }
}

#[test]
fn only_2014_stops_the_stunned_from_moving() {
    let mut arena: Arena = Arena::start(Edition::Srd51, cell(15, 5), vec![]);
    arena.apply(arena.hero_id, Condition::Stunned);
    assert_eq!(
        arena.move_hero_to(cell(5, 6)),
        Err(RuleViolation::CannotMove {
            combatant_id: arena.hero_id
        })
    );

    let mut arena: Arena = Arena::start(Edition::Srd52, cell(15, 5), vec![]);
    arena.apply(arena.hero_id, Condition::Stunned);
    assert!(arena.move_hero_to(cell(5, 6)).is_ok());
}

#[test]
fn a_creature_freed_during_its_turn_gets_its_movement_back() {
    let mut arena: Arena = Arena::start(Edition::Srd52, cell(15, 5), vec![]);
    arena.move_hero_to(cell(5, 7)).unwrap();
    arena.apply(arena.hero_id, Condition::Restrained);
    assert_eq!(
        arena.move_hero_to(cell(5, 8)),
        Err(RuleViolation::CannotMove {
            combatant_id: arena.hero_id
        })
    );

    arena.remove(arena.hero_id, Condition::Restrained);

    assert_eq!(arena.remaining_movement(), 20);
    assert!(arena.move_hero_to(cell(5, 11)).is_ok());
}

#[test]
fn the_charmed_cannot_attack_their_charmer() {
    let mut arena: Arena = Arena::start_adjacent(Edition::Srd52, vec![]);
    arena.apply(
        arena.hero_id,
        Condition::Charmed {
            charmer_id: arena.monster_id,
        },
    );

    assert_eq!(
        arena.battle.submit(Intent::Attack {
            attacker_id: arena.hero_id,
            target_id: arena.monster_id,
            attack_index: MELEE_ATTACK
        }),
        Err(RuleViolation::CharmedByTarget {
            combatant_id: arena.hero_id,
            charmer_id: arena.monster_id
        })
    );
}

#[test]
fn the_frightened_cannot_move_closer_to_what_they_fear() {
    let mut arena: Arena = Arena::start(Edition::Srd52, cell(10, 5), vec![]);
    arena.apply(
        arena.hero_id,
        Condition::Frightened {
            source_id: arena.monster_id,
        },
    );

    assert_eq!(
        arena.move_hero_to(cell(6, 5)),
        Err(RuleViolation::TooFrightenedToApproach {
            combatant_id: arena.hero_id,
            source_id: arena.monster_id
        })
    );
    assert!(arena.move_hero_to(cell(5, 6)).is_ok());
    assert!(arena.move_hero_to(cell(3, 6)).is_ok());
}

#[test]
fn crawling_costs_an_extra_foot_for_every_foot() {
    let mut arena: Arena = Arena::start(Edition::Srd52, cell(15, 5), vec![]);
    arena
        .battle
        .submit(Intent::DropProne {
            combatant_id: arena.hero_id,
        })
        .unwrap();
    assert_eq!(arena.remaining_movement(), 30);

    arena.move_hero_to(cell(5, 7)).unwrap();

    assert_eq!(arena.remaining_movement(), 10);
}

#[test]
fn crawling_through_difficult_terrain_costs_triple() {
    let mut arena: Arena = Arena::start(Edition::Srd51, cell(15, 5), vec![]);
    arena
        .command(DungeonMasterCommand::PlaceCombatant {
            combatant_id: arena.friend_id,
            position: cell(5, 6),
        })
        .unwrap();
    arena.apply(arena.hero_id, Condition::Prone);

    arena.move_hero_to(cell(5, 7)).unwrap();

    assert_eq!(arena.remaining_movement(), 30 - 15 - 10);
}

#[test]
fn standing_up_costs_half_the_speed() {
    let mut arena: Arena = Arena::start(Edition::Srd52, cell(15, 5), vec![]);
    arena.apply(arena.hero_id, Condition::Prone);

    let events: Vec<BattleEvent> = arena
        .battle
        .submit(Intent::StandUp {
            combatant_id: arena.hero_id,
        })
        .unwrap();

    assert_eq!(
        events,
        vec![BattleEvent::StoodUp {
            combatant_id: arena.hero_id,
            movement_cost_in_feet: 15,
            remaining_movement_in_feet: 15,
        }]
    );
    assert!(!arena.has(arena.hero_id, Condition::Prone));
}

#[test]
fn standing_up_needs_enough_movement_and_a_speed() {
    let mut arena: Arena = Arena::start(Edition::Srd52, cell(15, 5), vec![]);
    let stand_up: Intent = Intent::StandUp {
        combatant_id: arena.hero_id,
    };
    assert_eq!(
        arena.battle.submit(stand_up.clone()),
        Err(RuleViolation::DoesNotHaveCondition {
            combatant_id: arena.hero_id,
            condition: Condition::Prone
        })
    );

    arena.move_hero_to(cell(5, 9)).unwrap();
    arena.apply(arena.hero_id, Condition::Prone);
    assert_eq!(
        arena.battle.submit(stand_up.clone()),
        Err(RuleViolation::NotEnoughMovement {
            combatant_id: arena.hero_id,
            movement_cost_in_feet: 15,
            remaining_movement_in_feet: 10
        })
    );

    arena.apply(arena.hero_id, Condition::Restrained);
    assert_eq!(
        arena.battle.submit(stand_up),
        Err(RuleViolation::CannotMove {
            combatant_id: arena.hero_id
        })
    );
}

#[test]
fn only_2024_forbids_dropping_prone_without_a_speed() {
    for (edition, is_allowed) in [(Edition::Srd51, true), (Edition::Srd52, false)] {
        let mut arena: Arena = Arena::start(edition, cell(15, 5), vec![]);
        arena.apply(arena.hero_id, Condition::Restrained);

        let result: Result<Vec<BattleEvent>, RuleViolation> =
            arena.battle.submit(Intent::DropProne {
                combatant_id: arena.hero_id,
            });

        assert_eq!(result.is_ok(), is_allowed, "under {edition}");
    }
}

#[test]
fn a_grapple_ends_when_the_grappler_is_incapacitated() {
    let mut arena: Arena = Arena::start_adjacent(Edition::Srd52, vec![]);
    let grappled: Condition = Condition::Grappled {
        grappler_id: arena.monster_id,
    };
    arena.apply(arena.hero_id, grappled);

    let events: Vec<BattleEvent> = arena.apply(arena.monster_id, Condition::Stunned);

    assert!(events.contains(&BattleEvent::ConditionRemoved {
        combatant_id: arena.hero_id,
        condition: grappled,
        is_kept_up_by_an_effect: false,
    }));
}

#[test]
fn a_character_at_zero_hit_points_is_unconscious_and_wakes_up_prone() {
    let mut arena: Arena = Arena::start(Edition::Srd52, cell(15, 5), vec![]);

    arena.deal_damage(arena.hero_id, HIT_POINTS);
    assert!(arena.has(arena.hero_id, Condition::Unconscious));
    assert!(arena.has(arena.hero_id, Condition::Prone));
    assert_eq!(
        arena.command(DungeonMasterCommand::RemoveCondition {
            combatant_id: arena.hero_id,
            condition: Condition::Unconscious
        }),
        Err(RuleViolation::StillAtZeroHitPoints {
            combatant_id: arena.hero_id
        })
    );

    arena
        .command(DungeonMasterCommand::RestoreHitPoints {
            combatant_id: arena.hero_id,
            amount: 5,
        })
        .unwrap();
    assert_eq!(
        arena.combatant(arena.hero_id).life_state(),
        LifeState::Alive
    );
    let hero_conditions: &ActiveConditions = arena.combatant(arena.hero_id).conditions();
    assert_eq!(hero_conditions.all().len(), 1);
    assert!(hero_conditions.has(Condition::Prone));
}

#[test]
fn a_side_that_is_only_asleep_has_not_lost() {
    let mut arena: Arena = Arena::start(Edition::Srd52, cell(15, 5), vec![]);

    arena.apply(arena.monster_id, Condition::Unconscious);

    assert_eq!(arena.battle.phase(), BattlePhase::InProgress);
    assert!(!arena.combatant(arena.monster_id).is_down());
}

#[test]
fn the_dungeon_master_cannot_apply_a_condition_that_makes_no_sense() {
    let mut arena: Arena = Arena::start(Edition::Srd52, cell(15, 5), vec![]);
    let hero_id: CombatantID = arena.hero_id;
    let stranger_id: CombatantID = CombatantID::new(99);
    arena.apply(hero_id, Condition::Poisoned);
    let afraid_of_itself: Condition = Condition::Frightened { source_id: hero_id };

    for (condition, expected_error) in [
        (
            Condition::Poisoned,
            RuleViolation::AlreadyHasCondition {
                combatant_id: hero_id,
                condition: Condition::Poisoned,
            },
        ),
        (
            afraid_of_itself,
            RuleViolation::ImmuneToCondition {
                combatant_id: hero_id,
                condition: afraid_of_itself,
            },
        ),
        (
            Condition::Charmed {
                charmer_id: stranger_id,
            },
            RuleViolation::UnknownCombatant {
                combatant_id: stranger_id,
            },
        ),
    ] {
        assert_eq!(
            arena.command(DungeonMasterCommand::ApplyCondition {
                combatant_id: hero_id,
                condition
            }),
            Err(expected_error)
        );
    }
}

#[test]
fn creatures_that_cannot_see_or_harm_the_mover_make_no_opportunity_attacks() {
    let hero_id: CombatantID = CombatantID::new(0);
    for (is_on_the_mover, condition) in [
        (true, Condition::Invisible),
        (false, Condition::Blinded),
        (false, Condition::Stunned),
        (
            false,
            Condition::Charmed {
                charmer_id: hero_id,
            },
        ),
    ] {
        let mut arena: Arena = Arena::start_adjacent(Edition::Srd52, vec![]);
        let affected_id: CombatantID = if is_on_the_mover {
            arena.hero_id
        } else {
            arena.monster_id
        };
        arena.apply(affected_id, condition);

        arena.move_hero_to(cell(2, 5)).unwrap();

        assert!(
            arena.battle.interrupted_move().is_none(),
            "leaving with {condition}"
        );
    }
}

#[test]
fn a_condition_during_a_paused_move_can_stop_it_or_free_it() {
    for condition in [Condition::Prone, Condition::Restrained] {
        let mut arena: Arena = Arena::start_adjacent(Edition::Srd52, vec![]);
        arena.move_hero_to(cell(2, 5)).unwrap();
        assert!(arena.battle.interrupted_move().is_some());

        arena.apply(arena.hero_id, condition);

        assert!(arena.battle.interrupted_move().is_none());
        assert_eq!(arena.combatant(arena.hero_id).position(), cell(5, 5));
    }

    let mut arena: Arena = Arena::start_adjacent(Edition::Srd52, vec![]);
    arena.move_hero_to(cell(2, 5)).unwrap();
    arena.apply(arena.monster_id, Condition::Incapacitated);
    assert_eq!(arena.combatant(arena.hero_id).position(), cell(2, 5));
}

#[test]
fn only_2024_changes_initiative_for_the_invisible_and_the_incapacitated() {
    for (edition, condition, expected_state) in [
        (
            Edition::Srd52,
            Condition::Invisible,
            AdvantageState::Advantage,
        ),
        (
            Edition::Srd52,
            Condition::Incapacitated,
            AdvantageState::Disadvantage,
        ),
        (Edition::Srd51, Condition::Invisible, AdvantageState::Normal),
        (
            Edition::Srd51,
            Condition::Incapacitated,
            AdvantageState::Normal,
        ),
    ] {
        let mut arena: Arena = Arena::set_up(edition, cell(15, 5), vec![5; 4]);
        arena.apply(arena.hero_id, condition);

        let events: Vec<BattleEvent> = arena.battle.start().unwrap();

        let mut hero_advantage_state: Option<AdvantageState> = None;
        for event in events {
            if let BattleEvent::InitiativeRolled {
                combatant_id,
                initiative_roll,
                ..
            } = event
                && combatant_id == arena.hero_id
            {
                hero_advantage_state = Some(initiative_roll.advantage_state());
            }
        }
        assert_eq!(
            hero_advantage_state,
            Some(expected_state),
            "{condition} under {edition}"
        );
    }
}
