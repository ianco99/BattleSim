mod fixtures;

use fixtures::{Showdown, SpellBuilder};
use rules::actions::{ActionAim, ActionCost};
use rules::areas::{ActiveArea, AreaID, AreaMoment, AreaMovement, AreaRepeat, LastingArea};
use rules::attacks::DamageType;
use rules::battlefields::{AreaShape, Position};
use rules::combat::{BattleEvent, DungeonMasterCommand, Intent, RuleViolation};
use rules::combatants::{CombatantID, StatBlock};
use rules::conditions::{Condition, ConditionDuration, ConditionKind};
use rules::dice::DiceExpression;
use rules::effects::{Effect, EffectDuration, LastingEffect};
use rules::rulesets::Edition;
use rules::spells::Spell;

const FAILED_SAVE: u32 = 2;
const SUCCESSFUL_SAVE: u32 = 19;
const TEN_FT_AROUND_A_POINT: AreaShape = AreaShape::Sphere { radius_in_feet: 10 };
const TEN_FT_AROUND_THE_CASTER: AreaShape = AreaShape::Emanation { radius_in_feet: 10 };

fn acting_when(moments: &[AreaMoment]) -> LastingArea {
    LastingArea {
        moments: moments.to_vec(),
        ..LastingArea::default()
    }
}

fn enemy_at(column: u32, row: u32) -> (u32, StatBlock, Position) {
    (
        Showdown::ENEMY_SIDE,
        Showdown::sturdy("Enemy"),
        Showdown::cell(column, row),
    )
}

fn ally_at(column: u32, row: u32) -> (u32, StatBlock, Position) {
    (
        Showdown::CASTER_SIDE,
        Showdown::sturdy("Ally"),
        Showdown::cell(column, row),
    )
}

fn at_corner_of(column: u32, row: u32) -> ActionAim {
    ActionAim::Point {
        center: Showdown::cell(column, row),
    }
}

fn showdown_with(
    spell: Spell,
    aim: ActionAim,
    others: Vec<(u32, StatBlock, Position)>,
    dice: &[u32],
) -> Showdown {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(vec![spell], 5),
        others,
        dice,
    );
    showdown.cast(Showdown::FIRST_SPELL, 3, aim).unwrap();
    showdown
}

fn walk(
    showdown: &mut Showdown,
    combatant_id: CombatantID,
    cells: &[(u32, u32)],
) -> Vec<BattleEvent> {
    let mut waypoints: Vec<Position> = Vec::new();
    for (column, row) in cells {
        waypoints.push(Showdown::cell(*column, *row));
    }
    showdown
        .battle
        .submit(Intent::Move {
            combatant_id,
            waypoints,
        })
        .unwrap()
}

fn only_area_in(showdown: &Showdown) -> &ActiveArea {
    assert_eq!(showdown.battle.active_areas().len(), 1);
    &showdown.battle.active_areas()[0]
}

#[test]
fn an_area_burns_whoever_walks_into_it_and_lets_them_go_on() {
    let mut showdown: Showdown = showdown_with(
        SpellBuilder::burning_ground(
            TEN_FT_AROUND_A_POINT,
            acting_when(&[AreaMoment::CreatureEnters]),
        )
        .build(),
        at_corner_of(20, 10),
        vec![enemy_at(24, 10)],
        &[FAILED_SAVE, 3, 4],
    );
    let caster_id: CombatantID = showdown.caster_id;
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.end_turn_of(caster_id);

    let events: Vec<BattleEvent> = walk(&mut showdown, enemy_id, &[(20, 10)]);

    assert_eq!(Showdown::damage_amounts_in(&events), vec![(enemy_id, 7)]);
    assert_eq!(
        showdown.combatant(enemy_id).position(),
        Showdown::cell(20, 10)
    );
    assert_eq!(
        showdown.battle.active_turns()[0].remaining_movement_in_feet(),
        10
    );
    assert!(only_area_in(&showdown).has_occupant(enemy_id));
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn an_area_acts_on_a_creature_only_once_per_turn() {
    let mut showdown: Showdown = showdown_with(
        SpellBuilder::burning_ground(
            TEN_FT_AROUND_A_POINT,
            acting_when(&[AreaMoment::CreatureEnters, AreaMoment::TurnEnds]),
        )
        .build(),
        at_corner_of(20, 10),
        vec![enemy_at(22, 10)],
        &[FAILED_SAVE, 3, 4, FAILED_SAVE, 1, 1],
    );
    let caster_id: CombatantID = showdown.caster_id;
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.end_turn_of(caster_id);

    walk(&mut showdown, enemy_id, &[(21, 10), (22, 10), (21, 10)]);
    showdown.end_turn_of(enemy_id);
    assert_eq!(showdown.damage_taken_by(enemy_id), 7);

    showdown.end_turn_of(caster_id);
    showdown.end_turn_of(enemy_id);
    assert_eq!(showdown.damage_taken_by(enemy_id), 9);
}

#[test]
fn an_area_can_act_when_it_appears_or_wait_for_the_next_turn() {
    for (moments, damage_after_casting, damage_after_starting_a_turn) in [
        (vec![AreaMoment::AreaAppears], 7, 7),
        (vec![AreaMoment::TurnStarts], 0, 7),
    ] {
        let mut showdown: Showdown = showdown_with(
            SpellBuilder::burning_ground(TEN_FT_AROUND_A_POINT, acting_when(&moments)).build(),
            at_corner_of(20, 10),
            vec![enemy_at(20, 10)],
            if damage_after_casting == 0 {
                &[FAILED_SAVE, 3, 4]
            } else {
                &[3, 4, FAILED_SAVE]
            },
        );
        let caster_id: CombatantID = showdown.caster_id;
        let enemy_id: CombatantID = showdown.other_ids[0];
        assert_eq!(showdown.damage_taken_by(enemy_id), damage_after_casting);

        showdown.end_turn_of(caster_id);
        assert_eq!(
            showdown.damage_taken_by(enemy_id),
            damage_after_starting_a_turn
        );
        showdown.assert_replay_matches(Edition::Srd52);
    }
}

#[test]
fn an_area_around_the_caster_follows_and_spares_allies() {
    let mut showdown: Showdown = showdown_with(
        SpellBuilder::burning_ground(
            TEN_FT_AROUND_THE_CASTER,
            acting_when(&[AreaMoment::AreaReachesCreature]),
        )
        .sparing_allies()
        .build(),
        ActionAim::Oneself,
        vec![enemy_at(16, 10), ally_at(16, 12)],
        &[SUCCESSFUL_SAVE, 3, 4],
    );
    let caster_id: CombatantID = showdown.caster_id;
    let enemy_id: CombatantID = showdown.other_ids[0];
    let ally_id: CombatantID = showdown.other_ids[1];
    assert!(only_area_in(&showdown).occupant_ids().is_empty());

    walk(&mut showdown, caster_id, &[(14, 10)]);

    assert_eq!(showdown.damage_taken_by(enemy_id), 3);
    assert_eq!(showdown.damage_taken_by(ally_id), 0);
    assert_eq!(showdown.caster().position(), Showdown::cell(14, 10));
    assert!(!only_area_in(&showdown).has_occupant(caster_id));
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn an_area_that_reaches_a_creature_is_not_the_creature_entering() {
    let mut showdown: Showdown = showdown_with(
        SpellBuilder::burning_ground(
            TEN_FT_AROUND_THE_CASTER,
            acting_when(&[AreaMoment::CreatureEnters]),
        )
        .build(),
        ActionAim::Oneself,
        vec![enemy_at(16, 10)],
        &[],
    );
    let caster_id: CombatantID = showdown.caster_id;
    let enemy_id: CombatantID = showdown.other_ids[0];

    walk(&mut showdown, caster_id, &[(14, 10)]);

    assert_eq!(showdown.damage_taken_by(enemy_id), 0);
    assert!(only_area_in(&showdown).has_occupant(enemy_id));
}

#[test]
fn an_area_makes_walking_cost_more() {
    for (movement_cost_per_foot, remaining_movement_in_feet) in [(1, 15), (2, 5)] {
        let mut showdown: Showdown = showdown_with(
            SpellBuilder::burning_ground(
                TEN_FT_AROUND_A_POINT,
                LastingArea {
                    movement_cost_per_foot,
                    ..LastingArea::default()
                },
            )
            .build(),
            at_corner_of(20, 10),
            vec![enemy_at(23, 10)],
            &[],
        );
        let caster_id: CombatantID = showdown.caster_id;
        let enemy_id: CombatantID = showdown.other_ids[0];
        showdown.end_turn_of(caster_id);

        walk(&mut showdown, enemy_id, &[(20, 10)]);

        assert_eq!(
            showdown.battle.active_turns()[0].remaining_movement_in_feet(),
            remaining_movement_in_feet
        );
    }
}

#[test]
fn what_holds_inside_an_area_stops_outside() {
    let mut showdown: Showdown = showdown_with(
        SpellBuilder::burning_ground(
            TEN_FT_AROUND_A_POINT,
            LastingArea {
                effects_while_inside: vec![LastingEffect::HeavilyObscured],
                ..LastingArea::default()
            },
        )
        .build(),
        at_corner_of(20, 10),
        vec![enemy_at(20, 10)],
        &[],
    );
    let caster_id: CombatantID = showdown.caster_id;
    let enemy_id: CombatantID = showdown.other_ids[0];
    assert!(showdown.combatant(enemy_id).is_heavily_obscured());
    assert!(!showdown.combatant(enemy_id).has_in_view(showdown.caster()));
    assert!(!showdown.caster().has_in_view(showdown.combatant(enemy_id)));

    showdown.end_turn_of(caster_id);
    walk(&mut showdown, enemy_id, &[(24, 10)]);
    assert!(!showdown.combatant(enemy_id).is_heavily_obscured());

    walk(&mut showdown, enemy_id, &[(22, 10)]);
    assert!(!showdown.combatant(enemy_id).is_heavily_obscured());
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn an_area_keeps_concentration_and_ends_with_it() {
    let mut showdown: Showdown = showdown_with(
        SpellBuilder::burning_ground(
            TEN_FT_AROUND_A_POINT,
            LastingArea {
                effects_while_inside: vec![LastingEffect::SpeedHalved],
                ..LastingArea::default()
            },
        )
        .build(),
        at_corner_of(20, 10),
        vec![enemy_at(20, 10)],
        &[],
    );
    let caster_id: CombatantID = showdown.caster_id;
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.end_turn_of(caster_id);
    assert_eq!(
        showdown.battle.active_turns()[0].remaining_movement_in_feet(),
        15
    );
    walk(&mut showdown, enemy_id, &[(23, 10)]);
    showdown.end_turn_of(enemy_id);
    assert!(showdown.is_concentrating(caster_id));
    showdown.end_turn_of(caster_id);
    walk(&mut showdown, enemy_id, &[(20, 10)]);
    assert!(showdown.is_under(enemy_id, "burning-ground"));

    showdown
        .battle
        .submit(Intent::EndConcentration {
            combatant_id: caster_id,
        })
        .unwrap();

    assert!(showdown.battle.active_areas().is_empty());
    assert!(!showdown.is_under(enemy_id, "burning-ground"));
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn the_caster_moves_an_area_with_an_action() {
    let mut showdown: Showdown = showdown_with(
        SpellBuilder::burning_ground(
            TEN_FT_AROUND_A_POINT,
            LastingArea {
                moments: vec![AreaMoment::AreaReachesCreature],
                movement: Some(AreaMovement {
                    cost: Some(ActionCost::BonusAction),
                    distance_in_feet: 30,
                }),
                ..LastingArea::default()
            },
        )
        .build(),
        at_corner_of(20, 10),
        vec![enemy_at(26, 10)],
        &[FAILED_SAVE, 3, 4],
    );
    let caster_id: CombatantID = showdown.caster_id;
    let enemy_id: CombatantID = showdown.other_ids[0];
    let area_id: AreaID = only_area_in(&showdown).id();

    let too_far: Result<Vec<BattleEvent>, RuleViolation> =
        showdown.battle.submit(Intent::MoveArea {
            combatant_id: caster_id,
            area_id,
            aim: at_corner_of(27, 10),
        });
    assert_eq!(
        too_far,
        Err(RuleViolation::AreaMovedTooFar {
            area_id,
            distance_in_feet: 35,
            maximum_distance_in_feet: 30,
        })
    );

    showdown
        .battle
        .submit(Intent::MoveArea {
            combatant_id: caster_id,
            area_id,
            aim: at_corner_of(26, 10),
        })
        .unwrap();
    assert_eq!(showdown.damage_taken_by(enemy_id), 7);
    assert!(showdown.battle.active_turns()[0].has_used_bonus_action());

    let twice: Result<Vec<BattleEvent>, RuleViolation> = showdown.battle.submit(Intent::MoveArea {
        combatant_id: caster_id,
        area_id,
        aim: at_corner_of(25, 10),
    });
    assert_eq!(twice, Err(RuleViolation::AreaAlreadyMoved { area_id }));

    showdown.end_turn_of(caster_id);
    let by_someone_else: Result<Vec<BattleEvent>, RuleViolation> =
        showdown.battle.submit(Intent::MoveArea {
            combatant_id: enemy_id,
            area_id,
            aim: at_corner_of(25, 10),
        });
    assert_eq!(
        by_someone_else,
        Err(RuleViolation::NotTheirArea {
            combatant_id: enemy_id,
            area_id,
        })
    );
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn an_area_drifts_away_when_its_caster_starts_a_turn() {
    let mut showdown: Showdown = showdown_with(
        SpellBuilder::burning_ground(
            TEN_FT_AROUND_A_POINT,
            LastingArea {
                moments: vec![AreaMoment::AreaReachesCreature],
                drift_in_feet: 10,
                ..LastingArea::default()
            },
        )
        .build(),
        at_corner_of(20, 10),
        vec![enemy_at(23, 10)],
        &[FAILED_SAVE, 3, 4],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    assert!(!only_area_in(&showdown).has_occupant(enemy_id));

    showdown.end_turns_until_the_caster_acts_again();

    assert!(only_area_in(&showdown).has_occupant(enemy_id));
    assert_eq!(showdown.damage_taken_by(enemy_id), 7);
}

#[test]
fn thorns_hurt_with_every_step_and_stop_whoever_falls() {
    let thorns: LastingArea = LastingArea {
        effects_per_step_inside: vec![Effect::Damage {
            dice: DiceExpression::parse("1d4").unwrap(),
            damage_type: DamageType::Piercing,
        }],
        ..LastingArea::default()
    };
    for (earlier_damage, expected_column, damage_taken) in [(0, 18, 8), (57, 20, 60)] {
        let mut showdown: Showdown = showdown_with(
            SpellBuilder::burning_ground(TEN_FT_AROUND_A_POINT, thorns.clone()).build(),
            at_corner_of(20, 10),
            vec![enemy_at(22, 10), enemy_at(30, 30)],
            &[2, 2, 2, 2],
        );
        let caster_id: CombatantID = showdown.caster_id;
        let enemy_id: CombatantID = showdown.other_ids[0];
        showdown.end_turn_of(caster_id);
        if earlier_damage > 0 {
            showdown.deal_damage(enemy_id, earlier_damage);
        }

        walk(&mut showdown, enemy_id, &[(18, 10)]);

        assert_eq!(
            showdown.combatant(enemy_id).position(),
            Showdown::cell(expected_column, 10)
        );
        assert_eq!(showdown.damage_taken_by(enemy_id), damage_taken);
        showdown.assert_replay_matches(Edition::Srd52);
    }
}

#[test]
fn falling_prone_in_an_area_stops_the_walk() {
    let mut showdown: Showdown = showdown_with(
        SpellBuilder::burning_ground(
            TEN_FT_AROUND_A_POINT,
            acting_when(&[AreaMoment::CreatureEnters]),
        )
        .effects(vec![Effect::ApplyCondition {
            condition: ConditionKind::Prone,
            duration: ConditionDuration::UntilRemoved,
        }])
        .build(),
        at_corner_of(20, 10),
        vec![enemy_at(23, 10)],
        &[FAILED_SAVE],
    );
    let caster_id: CombatantID = showdown.caster_id;
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.end_turn_of(caster_id);

    let events: Vec<BattleEvent> = walk(&mut showdown, enemy_id, &[(18, 10)]);

    assert!(events.contains(&BattleEvent::MoveStopped {
        combatant_id: enemy_id
    }));
    assert_eq!(
        showdown.combatant(enemy_id).position(),
        Showdown::cell(21, 10)
    );
    assert!(showdown.has_condition(enemy_id, Condition::Prone));
}

#[test]
fn webs_hold_a_creature_until_it_breaks_free_or_is_moved_out() {
    let webs: Spell = SpellBuilder::burning_ground(
        TEN_FT_AROUND_A_POINT,
        LastingArea {
            moments: vec![AreaMoment::CreatureEnters, AreaMoment::TurnStarts],
            repeat: AreaRepeat::IsSpared,
            are_effects_lost_outside: true,
            ..LastingArea::default()
        },
    )
    .effects(Vec::new())
    .restraining_until_freed()
    .build();
    let mut showdown: Showdown = showdown_with(
        webs,
        at_corner_of(20, 10),
        vec![enemy_at(20, 10), enemy_at(19, 10)],
        &[FAILED_SAVE, SUCCESSFUL_SAVE, FAILED_SAVE],
    );
    let caster_id: CombatantID = showdown.caster_id;
    let first_id: CombatantID = showdown.other_ids[0];
    let second_id: CombatantID = showdown.other_ids[1];
    let restrained: Condition = Condition::Restrained;
    showdown.end_turn_of(caster_id);
    assert!(showdown.has_condition(first_id, restrained));

    showdown
        .battle
        .submit(Intent::BreakFree {
            combatant_id: first_id,
            condition: restrained,
        })
        .unwrap();
    assert!(!showdown.has_condition(first_id, restrained));
    assert!(showdown.is_concentrating(caster_id));

    showdown.end_turn_of(first_id);
    assert!(showdown.has_condition(second_id, restrained));
    showdown.command(DungeonMasterCommand::PlaceCombatant {
        combatant_id: second_id,
        position: Showdown::cell(30, 30),
    });
    assert!(!showdown.has_condition(second_id, restrained));
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn a_creature_already_held_can_fail_without_saving() {
    let mut showdown: Showdown = showdown_with(
        SpellBuilder::burning_ground(
            TEN_FT_AROUND_A_POINT,
            LastingArea {
                moments: vec![AreaMoment::TurnStarts],
                repeat: AreaRepeat::FailsWithoutSaving,
                ..LastingArea::default()
            },
        )
        .restraining_until_freed()
        .build(),
        at_corner_of(20, 10),
        vec![enemy_at(20, 10)],
        &[FAILED_SAVE, 1, 2, 3, 4],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.end_turns_until_the_caster_acts_again();
    assert_eq!(showdown.damage_taken_by(enemy_id), 3);
    showdown.end_turn_of(showdown.caster_id);
    assert_eq!(showdown.damage_taken_by(enemy_id), 10);
}

#[test]
fn an_area_without_words_stops_spells_that_need_them() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(
            vec![
                SpellBuilder::burning_ground(
                    TEN_FT_AROUND_A_POINT,
                    LastingArea {
                        effects_while_inside: vec![LastingEffect::NoVerbalSpells],
                        ..LastingArea::default()
                    },
                )
                .build(),
                SpellBuilder::fire_bolt().build(),
            ],
            5,
        ),
        vec![enemy_at(20, 10)],
        &[],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown
        .cast(Showdown::FIRST_SPELL, 3, at_corner_of(10, 10))
        .unwrap();
    showdown.end_turns_until_the_caster_acts_again();

    assert_eq!(
        showdown.cast_on(Showdown::SECOND_SPELL, 0, &[enemy_id]),
        Err(RuleViolation::CannotSpeakSpell {
            combatant_id: showdown.caster_id,
            spell_index: Showdown::SECOND_SPELL,
        })
    );
}

#[test]
fn an_area_without_concentration_ends_after_its_rounds() {
    let mut showdown: Showdown = showdown_with(
        SpellBuilder::burning_ground(
            TEN_FT_AROUND_A_POINT,
            LastingArea {
                effects_while_inside: vec![LastingEffect::SpeedHalved],
                ..LastingArea::default()
            },
        )
        .duration(EffectDuration::Rounds { count: 2 })
        .build(),
        at_corner_of(20, 10),
        vec![enemy_at(20, 10)],
        &[],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.end_turns_until_the_caster_acts_again();
    assert!(only_area_in(&showdown).has_occupant(enemy_id));
    showdown.end_turns_until_the_caster_acts_again();
    assert!(showdown.battle.active_areas().is_empty());
    assert!(!showdown.is_under(enemy_id, "burning-ground"));
}

#[test]
fn the_dungeon_master_ends_an_area_and_places_creatures_in_it_unharmed() {
    let mut showdown: Showdown = showdown_with(
        SpellBuilder::burning_ground(
            TEN_FT_AROUND_A_POINT,
            acting_when(&[AreaMoment::CreatureEnters]),
        )
        .build(),
        at_corner_of(20, 10),
        vec![enemy_at(30, 30)],
        &[],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    let area_id: AreaID = only_area_in(&showdown).id();

    showdown.command(DungeonMasterCommand::PlaceCombatant {
        combatant_id: enemy_id,
        position: Showdown::cell(20, 10),
    });
    assert!(only_area_in(&showdown).has_occupant(enemy_id));
    assert_eq!(showdown.damage_taken_by(enemy_id), 0);

    showdown.command(DungeonMasterCommand::EndArea { area_id });
    assert!(showdown.battle.active_areas().is_empty());
    assert!(!showdown.is_concentrating(showdown.caster_id));
    assert_eq!(
        showdown
            .battle
            .submit_dungeon_master_command(DungeonMasterCommand::EndArea { area_id }),
        Err(RuleViolation::UnknownArea { area_id })
    );
}

#[test]
fn a_creature_can_lose_its_action_and_be_poisoned_for_the_turn() {
    let mut showdown: Showdown = showdown_with(
        SpellBuilder::burning_ground(
            TEN_FT_AROUND_A_POINT,
            acting_when(&[AreaMoment::TurnStarts]),
        )
        .effects(vec![
            Effect::ApplyCondition {
                condition: ConditionKind::Poisoned,
                duration: ConditionDuration::UntilEndOfCurrentTurn,
            },
            Effect::LoseAction,
            Effect::LoseBonusAction,
        ])
        .build(),
        at_corner_of(20, 10),
        vec![enemy_at(20, 10)],
        &[FAILED_SAVE],
    );
    let caster_id: CombatantID = showdown.caster_id;
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.end_turn_of(caster_id);

    assert!(showdown.battle.active_turns()[0].has_used_action());
    assert!(showdown.battle.active_turns()[0].has_used_bonus_action());
    assert!(showdown.has_condition(enemy_id, Condition::Poisoned));

    showdown.end_turn_of(enemy_id);
    assert!(!showdown.has_condition(enemy_id, Condition::Poisoned));
}

#[test]
fn a_wall_covers_a_row_of_spaces_and_needs_a_direction() {
    let wall: Spell = SpellBuilder::burning_ground(
        AreaShape::Wall {
            length_in_feet: 30,
            width_in_feet: 5,
        },
        acting_when(&[AreaMoment::AreaAppears]),
    )
    .build();
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(vec![wall], 5),
        vec![
            enemy_at(20, 10),
            enemy_at(25, 10),
            enemy_at(26, 10),
            enemy_at(22, 11),
        ],
        &[3, 4, FAILED_SAVE, FAILED_SAVE],
    );
    assert_eq!(
        showdown.cast(
            Showdown::FIRST_SPELL,
            3,
            ActionAim::Wall {
                start: Showdown::cell(20, 10),
                toward: Showdown::cell(20, 10),
            }
        ),
        Err(RuleViolation::WallWithoutDirection {
            start: Showdown::cell(20, 10)
        })
    );

    let events: Vec<BattleEvent> = showdown
        .cast(
            Showdown::FIRST_SPELL,
            3,
            ActionAim::Wall {
                start: Showdown::cell(20, 10),
                toward: Showdown::cell(21, 10),
            },
        )
        .unwrap();

    assert_eq!(
        Showdown::damage_amounts_in(&events),
        vec![(showdown.other_ids[0], 7), (showdown.other_ids[1], 7)]
    );
}
