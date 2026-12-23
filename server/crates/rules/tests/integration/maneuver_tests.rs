use crate::fixtures::{Showdown, StatBlockBuilder};
use rules::actions::ActionCost;
use rules::attacks::DamageType;
use rules::battlefields::Position;
use rules::combat::{BattleEvent, DungeonMasterCommand, Intent, Maneuver, RuleViolation};
use rules::combatants::{CombatantID, CreatureSize, CreatureTrait, Skill, StatBlock};
use rules::conditions::{Condition, ConditionDuration, ConditionKind};
use rules::dice::DiceExpression;
use rules::effects::Effect;
use rules::rulesets::Edition;

fn wrestler() -> StatBlockBuilder {
    StatBlockBuilder::new("Wrestler")
        .hit_points(40)
        .strength(16)
}

fn face_off(
    edition: Edition,
    wrestler: StatBlockBuilder,
    enemy: StatBlock,
    dice: &[u32],
) -> Showdown {
    Showdown::start(
        edition,
        wrestler,
        vec![(Showdown::ENEMY_SIDE, enemy, Showdown::cell(11, 10))],
        dice,
    )
}

fn attempt(showdown: &mut Showdown, maneuver: Maneuver) -> Result<Vec<BattleEvent>, RuleViolation> {
    showdown.battle.submit(Intent::PerformManeuver {
        combatant_id: showdown.caster_id,
        target_id: showdown.other_ids[0],
        maneuver,
    })
}

fn is_held(showdown: &Showdown) -> bool {
    showdown.has_condition(
        showdown.other_ids[0],
        Condition::Grappled {
            grappler_id: showdown.caster_id,
        },
    )
}

fn break_free(showdown: &mut Showdown) -> Vec<BattleEvent> {
    let combatant_id: CombatantID = showdown.other_ids[0];
    showdown
        .battle
        .submit(Intent::BreakFree {
            combatant_id,
            condition: Condition::Grappled {
                grappler_id: showdown.caster_id,
            },
        })
        .unwrap()
}

fn walk(
    showdown: &mut Showdown,
    waypoints: Vec<Position>,
) -> Result<Vec<BattleEvent>, RuleViolation> {
    showdown.battle.submit(Intent::Move {
        combatant_id: showdown.caster_id,
        waypoints,
    })
}

#[test]
fn a_2014_grapple_is_a_contest_that_ties_do_not_win() {
    for (dice, expected_is_held) in [([10, 12], true), ([10, 13], false), ([10, 14], false)] {
        let mut showdown: Showdown =
            face_off(Edition::Srd51, wrestler(), Showdown::sturdy("Enemy"), &dice);
        attempt(&mut showdown, Maneuver::Grapple).unwrap();
        assert_eq!(is_held(&showdown), expected_is_held, "{dice:?}");
        showdown.assert_replay_matches(Edition::Srd51);
    }
}

#[test]
fn a_2024_grapple_is_a_saving_throw_of_the_target() {
    for (die_result, expected_is_held) in [(12, true), (13, false)] {
        let mut showdown: Showdown = face_off(
            Edition::Srd52,
            wrestler(),
            Showdown::sturdy("Enemy"),
            &[die_result],
        );
        attempt(&mut showdown, Maneuver::Grapple).unwrap();
        assert_eq!(is_held(&showdown), expected_is_held, "{die_result}");
        showdown.assert_replay_matches(Edition::Srd52);
    }
}

#[test]
fn a_maneuver_takes_the_action_of_a_creature_without_extra_attacks() {
    let mut showdown: Showdown =
        face_off(Edition::Srd52, wrestler(), Showdown::sturdy("Enemy"), &[1]);
    attempt(&mut showdown, Maneuver::Grapple).unwrap();
    assert!(attempt(&mut showdown, Maneuver::KnockProne).is_err());
}

#[test]
fn a_maneuver_can_replace_one_attack_of_a_character() {
    let mut showdown: Showdown = face_off(
        Edition::Srd52,
        wrestler().attacks_tradable_for_maneuvers(2),
        Showdown::sturdy("Enemy"),
        &[1, 15, 15, 4, 4],
    );

    attempt(&mut showdown, Maneuver::KnockProne).unwrap();
    assert!(showdown.has_condition(showdown.other_ids[0], Condition::Prone));
    showdown.attack_with(showdown.caster_id, showdown.other_ids[0]);
    assert!(attempt(&mut showdown, Maneuver::Grapple).is_err());
}

#[test]
fn a_creature_two_sizes_larger_cannot_be_grappled() {
    for (size, expected_is_possible) in [(CreatureSize::Large, true), (CreatureSize::Huge, false)] {
        let mut showdown: Showdown = face_off(
            Edition::Srd51,
            wrestler(),
            StatBlockBuilder::new("Enemy").size(size).build(),
            &[10, 10],
        );
        assert_eq!(
            attempt(&mut showdown, Maneuver::Grapple).is_ok(),
            expected_is_possible,
            "{size:?}"
        );
    }
}

#[test]
fn a_shove_pushes_the_target_one_square_away() {
    let mut showdown: Showdown =
        face_off(Edition::Srd52, wrestler(), Showdown::sturdy("Enemy"), &[1]);
    attempt(&mut showdown, Maneuver::PushAway).unwrap();
    assert_eq!(
        showdown.combatant(showdown.other_ids[0]).position(),
        Showdown::cell(12, 10)
    );
}

#[test]
fn a_2014_escape_is_a_contest_that_ties_do_not_win() {
    for (escape_roll, expected_is_held) in [(12, true), (13, true), (14, false)] {
        let mut showdown: Showdown = face_off(
            Edition::Srd51,
            wrestler(),
            Showdown::sturdy("Enemy"),
            &[10, 1, escape_roll, 10],
        );
        attempt(&mut showdown, Maneuver::Grapple).unwrap();
        assert!(is_held(&showdown));
        showdown.end_turn_of(showdown.caster_id);
        break_free(&mut showdown);
        assert_eq!(is_held(&showdown), expected_is_held, "{escape_roll}");
        showdown.assert_replay_matches(Edition::Srd51);
    }
}

#[test]
fn a_2024_escape_is_a_check_against_the_difficulty_class_of_the_grappler() {
    for (escape_roll, expected_is_held) in [(12, true), (13, false)] {
        let mut showdown: Showdown = face_off(
            Edition::Srd52,
            wrestler(),
            Showdown::sturdy("Enemy"),
            &[1, escape_roll],
        );
        attempt(&mut showdown, Maneuver::Grapple).unwrap();
        assert!(is_held(&showdown));
        showdown.end_turn_of(showdown.caster_id);
        break_free(&mut showdown);
        assert_eq!(is_held(&showdown), expected_is_held, "{escape_roll}");
        showdown.assert_replay_matches(Edition::Srd52);
    }
}

#[test]
fn an_escape_uses_the_better_of_athletics_and_acrobatics() {
    let athlete: StatBlockBuilder = StatBlockBuilder::new("Athlete")
        .hit_points(60)
        .strength(14)
        .dexterity(14);
    for (enemy, expected_skill) in [
        (
            athlete.clone().skill_proficiency(Skill::Athletics),
            Skill::Athletics,
        ),
        (
            athlete.skill_proficiency(Skill::Acrobatics),
            Skill::Acrobatics,
        ),
    ] {
        let mut showdown: Showdown = face_off(Edition::Srd52, wrestler(), enemy.build(), &[1, 9]);
        attempt(&mut showdown, Maneuver::Grapple).unwrap();
        showdown.end_turn_of(showdown.caster_id);
        let events: Vec<BattleEvent> = break_free(&mut showdown);
        assert!(events.iter().any(|event: &BattleEvent| matches!(
            event,
            BattleEvent::BreakFreeAttempted {
                escape_check,
                check_total: 13,
                is_successful: true,
                ..
            } if escape_check.skill == Some(expected_skill)
        )));
        assert!(!is_held(&showdown));
    }
}

#[test]
fn an_escape_takes_the_action_even_when_it_fails() {
    for (edition, dice) in [
        (Edition::Srd51, [10, 1, 2, 10].as_slice()),
        (Edition::Srd52, [1, 2].as_slice()),
    ] {
        let mut showdown: Showdown = face_off(edition, wrestler(), Showdown::sturdy("Enemy"), dice);
        attempt(&mut showdown, Maneuver::Grapple).unwrap();
        showdown.end_turn_of(showdown.caster_id);
        break_free(&mut showdown);
        assert!(is_held(&showdown));
        let second_attempt: Intent = Intent::BreakFree {
            combatant_id: showdown.other_ids[0],
            condition: Condition::Grappled {
                grappler_id: showdown.caster_id,
            },
        };
        assert!(showdown.battle.submit(second_attempt).is_err(), "{edition}");
    }
}

#[test]
fn a_grappled_creature_cannot_move_until_the_grapple_ends() {
    for edition in [Edition::Srd51, Edition::Srd52] {
        let runner: StatBlock = StatBlockBuilder::new("Runner")
            .hit_points(60)
            .creature_trait(CreatureTrait::Aggressive)
            .build();
        let mut showdown: Showdown = face_off(edition, wrestler(), runner, &[20, 1]);
        let caster_id: CombatantID = showdown.caster_id;
        let runner_id: CombatantID = showdown.other_ids[0];
        showdown.apply_condition(
            runner_id,
            Condition::Grappled {
                grappler_id: caster_id,
            },
        );
        showdown.end_turn_of(caster_id);

        let step: Vec<Position> = vec![Showdown::cell(11, 11)];
        assert!(matches!(
            showdown.battle.submit(Intent::Move {
                combatant_id: runner_id,
                waypoints: step.clone(),
            }),
            Err(RuleViolation::CannotMove { .. })
        ));
        assert!(matches!(
            showdown.battle.submit(Intent::MoveAggressively {
                combatant_id: runner_id,
                target_id: caster_id,
                waypoints: step.clone(),
            }),
            Err(RuleViolation::CannotMove { .. })
        ));
        showdown
            .battle
            .submit(Intent::Dash {
                combatant_id: runner_id,
                action_cost: ActionCost::Action,
            })
            .unwrap();
        assert!(matches!(
            showdown.battle.submit(Intent::Move {
                combatant_id: runner_id,
                waypoints: step.clone(),
            }),
            Err(RuleViolation::CannotMove { .. })
        ));

        showdown.command(DungeonMasterCommand::RemoveCondition {
            combatant_id: runner_id,
            condition: Condition::Grappled {
                grappler_id: caster_id,
            },
        });
        showdown
            .battle
            .submit(Intent::Move {
                combatant_id: runner_id,
                waypoints: step,
            })
            .unwrap();
        assert_eq!(
            showdown.combatant(runner_id).position(),
            Showdown::cell(11, 11)
        );
    }
}

#[test]
fn a_grapple_from_the_dungeon_master_can_be_escaped_too() {
    let mut showdown: Showdown = face_off(
        Edition::Srd51,
        wrestler(),
        Showdown::sturdy("Enemy"),
        &[14, 10],
    );
    showdown.apply_condition(
        showdown.other_ids[0],
        Condition::Grappled {
            grappler_id: showdown.caster_id,
        },
    );
    showdown.end_turn_of(showdown.caster_id);
    break_free(&mut showdown);
    assert!(!is_held(&showdown));
}

#[test]
fn a_grappler_drags_its_target_at_half_speed() {
    let mut showdown: Showdown =
        face_off(Edition::Srd52, wrestler(), Showdown::sturdy("Enemy"), &[1]);
    attempt(&mut showdown, Maneuver::Grapple).unwrap();
    assert!(walk(&mut showdown, vec![Showdown::cell(6, 10)]).is_err());
    walk(&mut showdown, vec![Showdown::cell(7, 10)]).unwrap();
    assert_eq!(
        showdown.combatant(showdown.other_ids[0]).position(),
        Showdown::cell(8, 10)
    );
    assert!(is_held(&showdown));
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn a_grappler_can_walk_through_its_target() {
    let mut showdown: Showdown =
        face_off(Edition::Srd52, wrestler(), Showdown::sturdy("Enemy"), &[1]);
    attempt(&mut showdown, Maneuver::Grapple).unwrap();
    walk(&mut showdown, vec![Showdown::cell(11, 10)]).unwrap();
    assert_eq!(
        showdown.combatant(showdown.other_ids[0]).position(),
        Showdown::cell(12, 10)
    );
}

#[test]
fn a_tiny_creature_is_carried_without_effort() {
    let mut showdown: Showdown = face_off(
        Edition::Srd52,
        wrestler(),
        StatBlockBuilder::new("Enemy")
            .size(CreatureSize::Tiny)
            .build(),
        &[1],
    );
    attempt(&mut showdown, Maneuver::Grapple).unwrap();
    walk(&mut showdown, vec![Showdown::cell(4, 10)]).unwrap();
    assert!(is_held(&showdown));
}

#[test]
fn a_grapple_ends_when_released_or_when_the_target_leaves_the_reach() {
    let mut showdown: Showdown =
        face_off(Edition::Srd52, wrestler(), Showdown::sturdy("Enemy"), &[1]);
    attempt(&mut showdown, Maneuver::Grapple).unwrap();
    showdown.command(DungeonMasterCommand::PlaceCombatant {
        combatant_id: showdown.other_ids[0],
        position: Showdown::cell(15, 10),
    });
    assert!(!is_held(&showdown));

    let mut second_showdown: Showdown =
        face_off(Edition::Srd52, wrestler(), Showdown::sturdy("Enemy"), &[1]);
    attempt(&mut second_showdown, Maneuver::Grapple).unwrap();
    second_showdown
        .battle
        .submit(Intent::ReleaseGrapple {
            combatant_id: second_showdown.caster_id,
            target_id: second_showdown.other_ids[0],
        })
        .unwrap();
    assert!(!is_held(&second_showdown));
}

#[test]
fn what_a_grapple_restrains_is_free_when_the_grapple_ends() {
    let tentacle: Vec<Effect> = vec![
        Effect::Damage {
            dice: DiceExpression::parse("1d4").unwrap(),
            damage_type: DamageType::Bludgeoning,
        },
        Effect::ApplyCondition {
            condition: ConditionKind::Grappled,
            duration: ConditionDuration::UntilEscaped {
                difficulty_class: Some(14),
            },
        },
        Effect::ApplyCondition {
            condition: ConditionKind::Restrained,
            duration: ConditionDuration::UntilGrappleEnds,
        },
    ];
    let mut showdown: Showdown = face_off(
        Edition::Srd51,
        wrestler().hit_effects(tentacle),
        Showdown::sturdy("Enemy"),
        &[15, 2, 14],
    );
    showdown.attack_with(showdown.caster_id, showdown.other_ids[0]);
    assert!(is_held(&showdown));
    assert!(showdown.has_condition(showdown.other_ids[0], Condition::Restrained));

    showdown.end_turn_of(showdown.caster_id);
    break_free(&mut showdown);
    assert!(!is_held(&showdown));
    assert!(!showdown.has_condition(showdown.other_ids[0], Condition::Restrained));
    showdown.assert_replay_matches(Edition::Srd51);
}
