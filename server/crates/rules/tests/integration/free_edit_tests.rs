use crate::fixtures::{Showdown, SpellBuilder, StatBlockBuilder};
use rules::actions::ActionAim;
use rules::attacks::DamageType;
use rules::battlefields::Position;
use rules::combat::{
    Battle, BattleEvent, BattlePhase, DungeonMasterCommand, Intent, RuleViolation,
};
use rules::combatants::{
    Ability, CheckKind, Combatant, CombatantAdjustment, CombatantID, LifeState, SavingThrow, SideID,
};
use rules::conditions::Condition;
use rules::dice::DiceExpression;
use rules::effects::Effect;
use rules::rulesets::Edition;

const FIRST_LEVEL: u32 = 1;

fn duel(dice: &[u32]) -> Showdown {
    Showdown::against_one(SpellBuilder::bless().build(), 1, dice)
}

fn skirmish(dice: &[u32]) -> Showdown {
    Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(vec![SpellBuilder::bless().build()], 1),
        vec![
            (
                Showdown::ENEMY_SIDE,
                Showdown::sturdy("Enemy"),
                Showdown::cell(11, 10),
            ),
            (
                Showdown::ENEMY_SIDE,
                Showdown::sturdy("Second enemy"),
                Showdown::cell(20, 10),
            ),
        ],
        dice,
    )
}

fn adjust(showdown: &mut Showdown, combatant_id: CombatantID, adjustment: CombatantAdjustment) {
    showdown.command(DungeonMasterCommand::AdjustCombatant {
        combatant_id,
        adjustment,
    });
}

fn freely(showdown: &mut Showdown, intent: Intent) -> Result<Vec<BattleEvent>, RuleViolation> {
    showdown
        .battle
        .submit_dungeon_master_command(DungeonMasterCommand::ActFreely { intent })
}

fn acting_ids(battle: &Battle) -> Vec<CombatantID> {
    let mut acting_ids: Vec<CombatantID> = Vec::new();
    for active_turn in battle.active_turns() {
        acting_ids.push(active_turn.combatant_id());
    }
    acting_ids
}

#[test]
fn spell_slots_can_be_given_back() {
    let mut showdown: Showdown = duel(&[]);
    let caster_id: CombatantID = showdown.caster_id;
    showdown
        .cast_on(Showdown::FIRST_SPELL, FIRST_LEVEL, &[caster_id])
        .unwrap();
    assert_eq!(showdown.caster().spell_slots().count_at(FIRST_LEVEL), 3);

    adjust(
        &mut showdown,
        caster_id,
        CombatantAdjustment::SpellSlots {
            slot_level: FIRST_LEVEL,
            count: 4,
        },
    );
    assert_eq!(showdown.caster().spell_slots().count_at(FIRST_LEVEL), 4);
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn hit_points_can_be_set_and_raising_them_revives() {
    let mut showdown: Showdown = skirmish(&[]);
    let enemy_id: CombatantID = showdown.other_ids[0];

    adjust(
        &mut showdown,
        enemy_id,
        CombatantAdjustment::HitPoints { current: 0 },
    );
    assert_eq!(showdown.combatant(enemy_id).life_state(), LifeState::Dead);

    adjust(
        &mut showdown,
        enemy_id,
        CombatantAdjustment::HitPoints { current: 12 },
    );
    assert_eq!(showdown.combatant(enemy_id).life_state(), LifeState::Alive);
    assert_eq!(showdown.combatant(enemy_id).hit_points().current(), 12);
    assert!(!showdown.has_condition(enemy_id, Condition::Unconscious));
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn a_life_state_can_be_set_directly() {
    let mut showdown: Showdown = skirmish(&[]);
    let enemy_id: CombatantID = showdown.other_ids[0];

    showdown.command(DungeonMasterCommand::SetLifeState {
        combatant_id: enemy_id,
        life_state: LifeState::Dead,
    });
    assert!(showdown.combatant(enemy_id).hit_points().is_at_zero());

    showdown.command(DungeonMasterCommand::SetLifeState {
        combatant_id: enemy_id,
        life_state: LifeState::Alive,
    });
    assert_eq!(showdown.combatant(enemy_id).hit_points().current(), 1);
    assert_eq!(showdown.combatant(enemy_id).life_state(), LifeState::Alive);
}

#[test]
fn a_used_action_can_be_given_back_only_during_the_turn() {
    let mut showdown: Showdown = duel(&[2, 2]);
    let caster_id: CombatantID = showdown.caster_id;
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.attack_with(caster_id, enemy_id);
    assert!(showdown.battle.active_turns()[0].has_used_action());

    adjust(
        &mut showdown,
        caster_id,
        CombatantAdjustment::Action { is_available: true },
    );
    showdown.attack_with(caster_id, enemy_id);

    assert_eq!(
        showdown
            .battle
            .submit_dungeon_master_command(DungeonMasterCommand::AdjustCombatant {
                combatant_id: enemy_id,
                adjustment: CombatantAdjustment::Action { is_available: true },
            }),
        Err(RuleViolation::NotThisCombatantsTurn {
            combatant_id: enemy_id
        })
    );
}

#[test]
fn names_and_sides_can_change_during_the_battle() {
    let mut showdown: Showdown = skirmish(&[]);
    let enemy_id: CombatantID = showdown.other_ids[0];
    adjust(
        &mut showdown,
        enemy_id,
        CombatantAdjustment::Name {
            name: String::from("Turncoat"),
        },
    );
    adjust(
        &mut showdown,
        enemy_id,
        CombatantAdjustment::Side {
            side_id: SideID::new(Showdown::CASTER_SIDE),
        },
    );
    let turncoat: &Combatant = showdown.combatant(enemy_id);
    assert_eq!(turncoat.name(), "Turncoat");
    assert_eq!(turncoat.side_id(), SideID::new(Showdown::CASTER_SIDE));

    assert!(matches!(
        showdown
            .battle
            .submit_dungeon_master_command(DungeonMasterCommand::AdjustCombatant {
                combatant_id: enemy_id,
                adjustment: CombatantAdjustment::Name {
                    name: String::from("  ")
                },
            }),
        Err(RuleViolation::UnusableName { .. })
    ));
}

#[test]
fn restoring_a_combatant_gives_everything_back() {
    let mut showdown: Showdown = duel(&[]);
    let caster_id: CombatantID = showdown.caster_id;
    showdown
        .cast_on(Showdown::FIRST_SPELL, FIRST_LEVEL, &[caster_id])
        .unwrap();
    showdown.apply_condition(caster_id, Condition::Poisoned);
    adjust(
        &mut showdown,
        caster_id,
        CombatantAdjustment::HitPoints { current: 5 },
    );

    showdown.command(DungeonMasterCommand::RestoreCombatant {
        combatant_id: caster_id,
    });
    assert_eq!(showdown.damage_taken_by(caster_id), 0);
    assert_eq!(showdown.caster().spell_slots().count_at(FIRST_LEVEL), 4);
    assert!(!showdown.has_condition(caster_id, Condition::Poisoned));
    assert!(!showdown.is_concentrating(caster_id));
    assert!(showdown.caster().active_effects().all().is_empty());
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn a_free_attack_ignores_turn_range_and_cost() {
    let mut showdown: Showdown = skirmish(&[15, 4]);
    let distant_enemy_id: CombatantID = showdown.other_ids[1];
    let caster_id: CombatantID = showdown.caster_id;

    let events: Vec<BattleEvent> = freely(
        &mut showdown,
        Intent::Attack {
            attacker_id: distant_enemy_id,
            target_id: caster_id,
            attack_index: 0,
        },
    )
    .unwrap();
    assert_eq!(Showdown::damage_amounts_in(&events), vec![(caster_id, 7)]);
    assert_eq!(acting_ids(&showdown.battle), vec![caster_id]);
    assert!(!showdown.battle.active_turns()[0].has_used_action());
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn a_free_casting_spends_no_slot_and_no_action() {
    let mut showdown: Showdown = duel(&[]);
    let caster_id: CombatantID = showdown.caster_id;
    freely(
        &mut showdown,
        Intent::CastSpell {
            caster_id,
            spell_index: Showdown::FIRST_SPELL,
            casting_level: FIRST_LEVEL,
            aim: ActionAim::Creatures {
                target_ids: vec![caster_id],
            },
        },
    )
    .unwrap();
    assert!(showdown.is_concentrating(caster_id));
    assert_eq!(showdown.caster().spell_slots().count_at(FIRST_LEVEL), 4);
    assert!(!showdown.battle.active_turns()[0].has_used_action());
}

#[test]
fn a_free_move_goes_any_distance_and_leaves_the_turn_alone() {
    let mut showdown: Showdown = duel(&[]);
    let caster_id: CombatantID = showdown.caster_id;
    let mut waypoints: Vec<Position> = Vec::new();
    for column in 0..=9 {
        waypoints.push(Showdown::cell(9 - column, 10));
    }
    freely(
        &mut showdown,
        Intent::Move {
            combatant_id: caster_id,
            waypoints,
        },
    )
    .unwrap();
    assert_eq!(showdown.caster().position(), Showdown::cell(0, 10));
    assert_eq!(
        showdown.battle.active_turns()[0].remaining_movement_in_feet(),
        30
    );
    assert!(showdown.battle.interrupted_move().is_none());
}

#[test]
fn a_rejected_free_action_records_nothing() {
    let mut showdown: Showdown = duel(&[]);
    let caster_id: CombatantID = showdown.caster_id;
    let event_count: usize = showdown.battle.event_log().len();
    assert!(
        freely(
            &mut showdown,
            Intent::Attack {
                attacker_id: caster_id,
                target_id: caster_id,
                attack_index: 9,
            },
        )
        .is_err()
    );
    assert_eq!(
        freely(
            &mut showdown,
            Intent::EndTurn {
                combatant_id: caster_id
            }
        ),
        Err(RuleViolation::OnlyInTurn {
            combatant_id: caster_id
        })
    );
    assert_eq!(showdown.battle.event_log().len(), event_count);
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn a_battle_that_ended_can_go_on() {
    let mut showdown: Showdown = duel(&[]);
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.deal_damage(enemy_id, 200);
    assert!(matches!(showdown.battle.phase(), BattlePhase::Ended { .. }));
    assert!(showdown.battle.active_turns().is_empty());

    showdown.command(DungeonMasterCommand::ResumeBattle);
    assert_eq!(showdown.battle.phase(), BattlePhase::InProgress);
    assert!(!showdown.battle.is_ending_automatic());
    assert_eq!(acting_ids(&showdown.battle), vec![showdown.caster_id]);
    showdown.end_turn_of(showdown.caster_id);
    assert_eq!(showdown.battle.phase(), BattlePhase::InProgress);
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn a_battle_of_one_side_starts_when_it_does_not_end_by_itself() {
    let mut battle: Battle = Showdown::empty_battle(&[10, 5]);
    for (name, column) in [("Ana", 0), ("Bo", 2)] {
        battle
            .add_combatant(
                SideID::new(Showdown::CASTER_SIDE),
                Showdown::sturdy(name),
                Showdown::cell(column, 0),
            )
            .unwrap();
    }
    assert_eq!(battle.start(), Err(RuleViolation::NotEnoughSides));
    battle
        .submit_dungeon_master_command(DungeonMasterCommand::SetAutomaticEnding {
            is_enabled: false,
        })
        .unwrap();
    battle.start().unwrap();
    assert_eq!(battle.phase(), BattlePhase::InProgress);
}

#[test]
fn the_turn_can_jump_to_anyone() {
    let mut showdown: Showdown = skirmish(&[]);
    let last_enemy_id: CombatantID = showdown.other_ids[1];
    showdown.command(DungeonMasterCommand::StartTurnOf {
        combatant_id: last_enemy_id,
    });
    assert_eq!(acting_ids(&showdown.battle), vec![last_enemy_id]);
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn a_combatant_sent_away_comes_back_as_it_left() {
    let mut showdown: Showdown = skirmish(&[]);
    let caster_id: CombatantID = showdown.caster_id;
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.deal_damage(enemy_id, 10);
    showdown.command(DungeonMasterCommand::SendAway {
        combatant_id: enemy_id,
    });
    assert!(showdown.battle.combatant(enemy_id).is_none());
    assert_eq!(showdown.battle.combatant_name(enemy_id), "Enemy");
    assert_eq!(showdown.battle.turn_order().len(), 2);

    showdown.command(DungeonMasterCommand::BringBack {
        combatant_id: enemy_id,
        position: Showdown::cell(3, 3),
    });
    assert_eq!(showdown.damage_taken_by(enemy_id), 10);
    assert_eq!(
        showdown.combatant(enemy_id).position(),
        Showdown::cell(3, 3)
    );
    assert_eq!(showdown.battle.turn_order().len(), 3);
    assert_eq!(acting_ids(&showdown.battle), vec![caster_id]);
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn sending_the_acting_combatant_away_passes_the_turn_on() {
    let mut showdown: Showdown = skirmish(&[]);
    let caster_id: CombatantID = showdown.caster_id;
    showdown.command(DungeonMasterCommand::SetAutomaticEnding { is_enabled: false });
    showdown.command(DungeonMasterCommand::SendAway {
        combatant_id: caster_id,
    });
    assert_eq!(acting_ids(&showdown.battle), vec![showdown.other_ids[0]]);
    assert_eq!(showdown.battle.round(), 1);
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn a_caster_sent_away_takes_the_spell_along() {
    let mut showdown: Showdown = skirmish(&[]);
    let caster_id: CombatantID = showdown.caster_id;
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown
        .cast_on(Showdown::FIRST_SPELL, FIRST_LEVEL, &[caster_id, enemy_id])
        .unwrap();
    showdown.command(DungeonMasterCommand::SetAutomaticEnding { is_enabled: false });
    showdown.command(DungeonMasterCommand::SendAway {
        combatant_id: caster_id,
    });
    assert!(
        showdown
            .combatant(enemy_id)
            .active_effects()
            .all()
            .is_empty()
    );
}

#[test]
fn enemies_that_are_away_keep_the_battle_open() {
    let mut showdown: Showdown = duel(&[]);
    let caster_id: CombatantID = showdown.caster_id;
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.command(DungeonMasterCommand::SendAway {
        combatant_id: enemy_id,
    });
    assert_eq!(showdown.battle.phase(), BattlePhase::InProgress);
    assert!(showdown.battle.is_one_side_left());
    showdown.end_turn_of(caster_id);
    assert_eq!(showdown.battle.phase(), BattlePhase::InProgress);

    showdown.command(DungeonMasterCommand::RemoveCombatant {
        combatant_id: enemy_id,
    });
    assert!(showdown.battle.away_combatant(enemy_id).is_none());
    assert!(matches!(showdown.battle.phase(), BattlePhase::Ended { .. }));
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn a_combatant_can_be_added_away_from_the_battlefield() {
    let mut battle: Battle = Showdown::empty_battle(&[10, 5]);
    let away_id: CombatantID = battle.add_away_combatant(
        SideID::new(Showdown::ENEMY_SIDE),
        Showdown::sturdy("Guard"),
        Showdown::cell(500, 500),
    );
    assert!(battle.combatant(away_id).is_none());
    assert_eq!(
        battle.away_combatant(away_id).unwrap().position(),
        Showdown::cell(500, 500)
    );
}

#[test]
fn everyone_can_be_sent_away_and_come_back() {
    let mut showdown: Showdown = duel(&[]);
    showdown.command(DungeonMasterCommand::SetAutomaticEnding { is_enabled: false });
    let everyone: Vec<CombatantID> = vec![showdown.caster_id, showdown.other_ids[0]];
    for combatant_id in &everyone {
        showdown.command(DungeonMasterCommand::SendAway {
            combatant_id: *combatant_id,
        });
    }
    assert!(showdown.battle.active_turns().is_empty());
    for (combatant_id, column) in [(everyone[0], 1), (everyone[1], 4)] {
        showdown.command(DungeonMasterCommand::BringBack {
            combatant_id,
            position: Showdown::cell(column, 1),
        });
    }
    assert_eq!(showdown.battle.turn_order().len(), 2);
    assert_eq!(acting_ids(&showdown.battle), vec![everyone[0]]);
    showdown.end_turn_of(everyone[0]);
    assert_eq!(acting_ids(&showdown.battle), vec![everyone[1]]);
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn a_free_spell_that_is_shielded_leaves_no_free_turn_behind() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(vec![SpellBuilder::shield().build()], 1),
        vec![(
            Showdown::ENEMY_SIDE,
            Showdown::sturdy("Enemy"),
            Showdown::cell(20, 10),
        )],
        &[12],
    );
    let caster_id: CombatantID = showdown.caster_id;
    let enemy_id: CombatantID = showdown.other_ids[0];
    freely(
        &mut showdown,
        Intent::Attack {
            attacker_id: enemy_id,
            target_id: caster_id,
            attack_index: 0,
        },
    )
    .unwrap();
    assert!(showdown.battle.interrupted_action().is_some());

    showdown
        .react_with(caster_id, Showdown::FIRST_SPELL, FIRST_LEVEL)
        .unwrap();
    assert!(showdown.battle.interrupted_action().is_none());
    assert_eq!(showdown.damage_taken_by(caster_id), 0);
    assert_eq!(showdown.caster().spell_slots().count_at(FIRST_LEVEL), 3);
    assert_eq!(acting_ids(&showdown.battle), vec![caster_id]);
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn an_improvised_trap_rolls_its_damage_once_for_everyone() {
    let mut showdown: Showdown = skirmish(&[4, 3, 20, 2]);
    let target_ids: Vec<CombatantID> = showdown.other_ids.clone();
    let events: Vec<BattleEvent> = showdown
        .battle
        .submit_dungeon_master_command(DungeonMasterCommand::ImproviseEffect {
            name: String::from("Falling rocks"),
            source_id: None,
            target_ids: target_ids.clone(),
            effects: vec![Effect::RequireSavingThrow {
                saving_throw: SavingThrow {
                    ability: Ability::Dexterity,
                    difficulty_class: 12,
                },
                failure_effects: vec![Effect::Damage {
                    dice: DiceExpression::parse("2d6").unwrap(),
                    damage_type: DamageType::Bludgeoning,
                }],
                is_damage_halved_on_success: true,
            }],
        })
        .unwrap();
    assert_eq!(
        Showdown::damage_amounts_in(&events),
        vec![(target_ids[0], 3), (target_ids[1], 7)]
    );
    assert_eq!(
        events[0].describe(&showdown.battle),
        "Falling rocks affects Enemy, Second enemy"
    );
}

#[test]
fn checks_can_be_rolled_for_a_group() {
    let mut showdown: Showdown = skirmish(&[12, 8]);
    let combatant_ids: Vec<CombatantID> = showdown.other_ids.clone();
    let events: Vec<BattleEvent> = showdown
        .battle
        .submit_dungeon_master_command(DungeonMasterCommand::RollChecks {
            combatant_ids,
            check: CheckKind::Ability {
                ability: Ability::Wisdom,
            },
            difficulty_class: Some(10),
        })
        .unwrap();
    assert_eq!(events.len(), 2);
    assert!(events[0].describe(&showdown.battle).ends_with("success"));
    assert!(events[1].describe(&showdown.battle).ends_with("failure"));
}

#[test]
fn hidden_hit_points_stay_out_of_the_descriptions() {
    let mut showdown: Showdown = skirmish(&[]);
    let enemy_id: CombatantID = showdown.other_ids[0];
    let events: Vec<BattleEvent> = showdown
        .battle
        .submit_dungeon_master_command(DungeonMasterCommand::AdjustCombatant {
            combatant_id: enemy_id,
            adjustment: CombatantAdjustment::HitPoints { current: 37 },
        })
        .unwrap();
    assert_eq!(events[0].hit_points_owner_id(), Some(enemy_id));
    assert!(events[0].describe(&showdown.battle).contains("37"));
    assert!(
        !events[0]
            .describe_without_hit_points(&showdown.battle)
            .contains("37")
    );
}

#[test]
fn a_downed_player_character_set_to_zero_starts_dying() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        StatBlockBuilder::new("Hero").makes_death_saving_throws(),
        vec![
            (
                Showdown::CASTER_SIDE,
                Showdown::sturdy("Friend"),
                Showdown::cell(9, 10),
            ),
            (
                Showdown::ENEMY_SIDE,
                Showdown::sturdy("Enemy"),
                Showdown::cell(11, 10),
            ),
        ],
        &[],
    );
    let hero_id: CombatantID = showdown.caster_id;
    adjust(
        &mut showdown,
        hero_id,
        CombatantAdjustment::HitPoints { current: 0 },
    );
    assert_eq!(
        showdown.caster().life_state(),
        LifeState::Dying {
            successes: 0,
            failures: 0
        }
    );
    assert!(showdown.has_condition(hero_id, Condition::Unconscious));
}
