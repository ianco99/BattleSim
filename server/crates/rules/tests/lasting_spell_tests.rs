mod fixtures;

use fixtures::{Showdown, SpecialActionBuilder, SpellBuilder, StatBlockBuilder};
use rules::actions::ActionAim;
use rules::attacks::{AttackOutcome, DamageType};
use rules::battlefields::Position;
use rules::combat::{BattleEvent, DungeonMasterCommand, Intent, RuleViolation};
use rules::combatants::{CombatantID, CreatureType, LifeState, StatBlock};
use rules::conditions::{Condition, ConditionKind};
use rules::dice::{D20Roll, DiceExpression};
use rules::effects::{Effect, EffectEndTrigger};
use rules::rulesets::Edition;

const HIT: u32 = 15;
const FAILED_SAVE: u32 = 3;
const SUCCESSFUL_SAVE: u32 = 18;

fn enemy_at(column: u32) -> (u32, StatBlock, Position) {
    (
        Showdown::ENEMY_SIDE,
        Showdown::sturdy("Enemy"),
        Showdown::cell(column, 10),
    )
}

fn ally_at(column: u32) -> (u32, StatBlock, Position) {
    (
        Showdown::CASTER_SIDE,
        Showdown::sturdy("Ally"),
        Showdown::cell(column, 10),
    )
}

#[test]
fn bless_adds_a_die_to_attack_rolls() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(vec![SpellBuilder::bless().build()], 1),
        vec![ally_at(11), enemy_at(12)],
        &[8, 3, 1],
    );
    let ally_id: CombatantID = showdown.other_ids[0];
    let enemy_id: CombatantID = showdown.other_ids[1];
    showdown.cast_on(0, 1, &[ally_id]).unwrap();
    showdown.end_turn_of(showdown.caster_id);

    let events: Vec<BattleEvent> = showdown.attack_with(ally_id, enemy_id);

    assert_eq!(
        Showdown::attack_rolls_in(&events),
        vec![(D20Roll::Normal { die_result: 8 }, 11, AttackOutcome::Hit)]
    );
    assert_eq!(showdown.damage_taken_by(enemy_id), 4);
}

#[test]
fn bless_from_two_casters_counts_once() {
    let second_caster: StatBlock =
        Showdown::caster_with(vec![SpellBuilder::bless().build()], 1).build();
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(vec![SpellBuilder::bless().build()], 1),
        vec![
            (Showdown::CASTER_SIDE, second_caster, Showdown::cell(9, 10)),
            ally_at(11),
            enemy_at(12),
        ],
        &[8, 1],
    );
    let second_caster_id: CombatantID = showdown.other_ids[0];
    let ally_id: CombatantID = showdown.other_ids[1];
    let enemy_id: CombatantID = showdown.other_ids[2];
    showdown.cast_on(0, 1, &[ally_id]).unwrap();
    showdown.end_turn_of(showdown.caster_id);
    showdown
        .battle
        .submit(Intent::CastSpell {
            caster_id: second_caster_id,
            spell_index: 0,
            casting_level: 1,
            aim: ActionAim::Creatures {
                target_ids: vec![ally_id],
            },
        })
        .unwrap();
    showdown.end_turn_of(second_caster_id);

    let events: Vec<BattleEvent> = showdown.attack_with(ally_id, enemy_id);

    assert_eq!(showdown.combatant(ally_id).active_effects().all().len(), 2);
    assert_eq!(
        Showdown::attack_rolls_in(&events),
        vec![(D20Roll::Normal { die_result: 8 }, 9, AttackOutcome::Miss)]
    );
}

#[test]
fn bane_takes_a_die_from_saving_throws_and_attack_rolls() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(
            vec![
                SpellBuilder::bane().build(),
                SpellBuilder::sacred_flame().build(),
            ],
            1,
        ),
        vec![enemy_at(11)],
        &[FAILED_SAVE, 11, 2, 5, 14, 2],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.cast_on(0, 1, &[enemy_id]).unwrap();
    assert!(showdown.is_under(enemy_id, "bane"));
    showdown.end_turn_of(showdown.caster_id);

    let attack_events: Vec<BattleEvent> = showdown.attack_with(enemy_id, showdown.caster_id);
    assert_eq!(
        Showdown::attack_rolls_in(&attack_events),
        vec![(D20Roll::Normal { die_result: 11 }, 9, AttackOutcome::Miss)]
    );
    showdown.end_turn_of(enemy_id);

    showdown.cast_on(1, 0, &[enemy_id]).unwrap();
    assert_eq!(showdown.damage_taken_by(enemy_id), 5);
}

#[test]
fn a_saved_creature_is_not_under_bane() {
    let mut showdown: Showdown =
        Showdown::against_one(SpellBuilder::bane().build(), 1, &[SUCCESSFUL_SAVE]);
    let enemy_id: CombatantID = showdown.other_ids[0];

    showdown.cast_on(0, 1, &[enemy_id]).unwrap();

    assert!(!showdown.is_under(enemy_id, "bane"));
    assert!(!showdown.is_concentrating(showdown.caster_id));
}

#[test]
fn bless_helps_with_death_saving_throws() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(vec![SpellBuilder::bless().build()], 1),
        vec![
            (
                Showdown::CASTER_SIDE,
                StatBlockBuilder::new("Hero")
                    .makes_death_saving_throws()
                    .build(),
                Showdown::cell(11, 10),
            ),
            enemy_at(12),
        ],
        &[8, 2],
    );
    let hero_id: CombatantID = showdown.other_ids[0];
    showdown.cast_on(0, 1, &[hero_id]).unwrap();
    showdown.deal_damage(hero_id, 10);

    showdown.end_turn_of(showdown.caster_id);

    assert_eq!(
        showdown.combatant(hero_id).life_state(),
        LifeState::Dying {
            successes: 1,
            failures: 0
        }
    );
}

#[test]
fn a_spell_with_several_targets_takes_fewer_but_not_the_same_one_twice() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(vec![SpellBuilder::bless().build()], 1),
        vec![ally_at(9), ally_at(11), ally_at(12), enemy_at(13)],
        &[],
    );
    let caster_id: CombatantID = showdown.caster_id;
    let ally_ids: Vec<CombatantID> = showdown.other_ids[..3].to_vec();

    assert_eq!(
        showdown.cast_on(0, 1, &[ally_ids[0], ally_ids[0]]),
        Err(RuleViolation::RepeatedTarget {
            target_id: ally_ids[0]
        })
    );
    assert_eq!(
        showdown.cast_on(0, 1, &[]),
        Err(RuleViolation::WrongTargetCount {
            minimum_count: 1,
            maximum_count: 3,
            given_count: 0,
        })
    );
    assert_eq!(
        showdown.cast_on(0, 1, &[ally_ids[0], ally_ids[1], ally_ids[2], caster_id]),
        Err(RuleViolation::WrongTargetCount {
            minimum_count: 1,
            maximum_count: 3,
            given_count: 4,
        })
    );
    showdown
        .cast_on(0, 2, &[ally_ids[0], ally_ids[1], ally_ids[2], caster_id])
        .unwrap();
    assert!(showdown.is_under(caster_id, "bless"));
}

#[test]
fn hold_person_paralyzes_until_a_repeated_saving_throw_succeeds() {
    let mut showdown: Showdown = Showdown::against_one(
        SpellBuilder::hold_person().build(),
        5,
        &[FAILED_SAVE, FAILED_SAVE, SUCCESSFUL_SAVE],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.cast_on(0, 2, &[enemy_id]).unwrap();
    assert!(showdown.has_condition(enemy_id, Condition::Paralyzed));

    showdown.end_turn_of(showdown.caster_id);
    showdown.end_turn_of(enemy_id);
    assert!(showdown.has_condition(enemy_id, Condition::Paralyzed));
    assert!(showdown.is_concentrating(showdown.caster_id));

    showdown.end_turn_of(showdown.caster_id);
    showdown.end_turn_of(enemy_id);
    assert!(!showdown.has_condition(enemy_id, Condition::Paralyzed));
    assert!(!showdown.is_concentrating(showdown.caster_id));
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn hold_person_only_works_on_humanoids() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(vec![SpellBuilder::hold_person().build()], 1),
        vec![(
            Showdown::ENEMY_SIDE,
            StatBlockBuilder::new("Wolf")
                .creature_type(CreatureType::Beast)
                .build(),
            Showdown::cell(12, 10),
        )],
        &[],
    );
    let wolf_id: CombatantID = showdown.other_ids[0];
    let event_count: usize = showdown.battle.event_log().len();

    assert_eq!(
        showdown.cast_on(0, 2, &[wolf_id]),
        Err(RuleViolation::WrongCreatureType {
            target_id: wolf_id,
            creature_type: CreatureType::Humanoid,
        })
    );
    assert_eq!(showdown.battle.event_log().len(), event_count);
}

#[test]
fn a_creature_immune_to_the_condition_is_not_held() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(vec![SpellBuilder::hold_person().build()], 1),
        vec![(
            Showdown::ENEMY_SIDE,
            StatBlockBuilder::new("Free Spirit")
                .immune_to(ConditionKind::Paralyzed)
                .build(),
            Showdown::cell(12, 10),
        )],
        &[FAILED_SAVE],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];

    let events: Vec<BattleEvent> = showdown.cast_on(0, 2, &[enemy_id]).unwrap();

    assert!(events.contains(&BattleEvent::ConditionPrevented {
        combatant_id: enemy_id,
        condition: Condition::Paralyzed,
    }));
    assert!(!showdown.is_under(enemy_id, "hold-person"));
    assert!(!showdown.is_concentrating(showdown.caster_id));
}

#[test]
fn a_condition_from_elsewhere_outlives_the_spell_that_also_caused_it() {
    let mut showdown: Showdown =
        Showdown::against_one(SpellBuilder::hold_person().build(), 5, &[FAILED_SAVE]);
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.apply_condition(enemy_id, Condition::Paralyzed);
    showdown.cast_on(0, 2, &[enemy_id]).unwrap();

    showdown
        .battle
        .submit(Intent::EndConcentration {
            combatant_id: showdown.caster_id,
        })
        .unwrap();

    assert!(!showdown.is_under(enemy_id, "hold-person"));
    assert!(showdown.has_condition(enemy_id, Condition::Paralyzed));
}

#[test]
fn the_dungeon_master_removing_the_condition_ends_the_spell_on_that_creature() {
    let mut showdown: Showdown =
        Showdown::against_one(SpellBuilder::hold_person().build(), 5, &[FAILED_SAVE]);
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.cast_on(0, 2, &[enemy_id]).unwrap();

    showdown.command(DungeonMasterCommand::RemoveCondition {
        combatant_id: enemy_id,
        condition: Condition::Paralyzed,
    });

    assert!(!showdown.is_under(enemy_id, "hold-person"));
    assert!(!showdown.is_concentrating(showdown.caster_id));
}

#[test]
fn guiding_bolt_gives_advantage_to_one_attack() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(vec![SpellBuilder::guiding_bolt().build()], 1),
        vec![ally_at(11), ally_at(13), enemy_at(12)],
        &[HIT, 1, 1, 1, 1, 2, 12, 4, 9],
    );
    let first_ally_id: CombatantID = showdown.other_ids[0];
    let second_ally_id: CombatantID = showdown.other_ids[1];
    let enemy_id: CombatantID = showdown.other_ids[2];
    showdown.cast_on(0, 1, &[enemy_id]).unwrap();
    assert!(showdown.is_under(enemy_id, "guiding-bolt"));
    showdown.end_turn_of(showdown.caster_id);

    let first_events: Vec<BattleEvent> = showdown.attack_with(first_ally_id, enemy_id);
    assert_eq!(
        Showdown::attack_rolls_in(&first_events)[0].0,
        D20Roll::Advantage {
            first_die_result: 2,
            second_die_result: 12
        }
    );
    assert!(!showdown.is_under(enemy_id, "guiding-bolt"));
    showdown.end_turn_of(first_ally_id);

    let second_events: Vec<BattleEvent> = showdown.attack_with(second_ally_id, enemy_id);
    assert_eq!(
        Showdown::attack_rolls_in(&second_events)[0].0,
        D20Roll::Normal { die_result: 9 }
    );
}

#[test]
fn guiding_bolt_wears_off_when_the_next_turn_of_its_caster_ends() {
    let mut showdown: Showdown =
        Showdown::against_one(SpellBuilder::guiding_bolt().build(), 5, &[HIT, 1, 1, 1, 1]);
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.cast_on(0, 1, &[enemy_id]).unwrap();

    showdown.end_turns_until_the_caster_acts_again();
    assert!(showdown.is_under(enemy_id, "guiding-bolt"));
    showdown.end_turn_of(showdown.caster_id);
    assert!(!showdown.is_under(enemy_id, "guiding-bolt"));
}

#[test]
fn invisibility_ends_when_its_target_attacks() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(vec![SpellBuilder::invisibility().build()], 1),
        vec![ally_at(11), enemy_at(12)],
        &[2, 3],
    );
    let ally_id: CombatantID = showdown.other_ids[0];
    let enemy_id: CombatantID = showdown.other_ids[1];
    showdown.cast_on(0, 2, &[ally_id]).unwrap();
    assert!(showdown.has_condition(ally_id, Condition::Invisible));
    showdown.end_turn_of(showdown.caster_id);

    let events: Vec<BattleEvent> = showdown.attack_with(ally_id, enemy_id);

    assert_eq!(
        Showdown::attack_rolls_in(&events)[0].0,
        D20Roll::Advantage {
            first_die_result: 2,
            second_die_result: 3
        }
    );
    assert!(!showdown.has_condition(ally_id, Condition::Invisible));
    assert!(!showdown.is_concentrating(showdown.caster_id));
}

#[test]
fn invisibility_ends_when_its_target_casts_a_spell() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(
            vec![
                SpellBuilder::invisibility().build(),
                SpellBuilder::sacred_flame().build(),
            ],
            1,
        ),
        vec![enemy_at(15)],
        &[1, SUCCESSFUL_SAVE],
    );
    let caster_id: CombatantID = showdown.caster_id;
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.cast_on(0, 2, &[caster_id]).unwrap();
    assert!(showdown.is_under(caster_id, "invisibility"));
    showdown.end_turns_until_the_caster_acts_again();
    assert!(showdown.is_under(caster_id, "invisibility"));

    showdown.cast_on(1, 0, &[enemy_id]).unwrap();

    assert!(!showdown.is_under(caster_id, "invisibility"));
}

#[test]
fn a_spell_without_the_damage_trigger_survives_dealing_damage() {
    for (end_triggers, is_still_invisible) in [
        (vec![EffectEndTrigger::TargetAttacks], true),
        (
            vec![
                EffectEndTrigger::TargetAttacks,
                EffectEndTrigger::TargetDealsDamage,
            ],
            false,
        ),
    ] {
        let breather: StatBlock = StatBlockBuilder::new("Breather")
            .hit_points(60)
            .special_action(
                SpecialActionBuilder::new("Fire Breath")
                    .effect(Effect::Damage {
                        dice: DiceExpression::parse("1d6").unwrap(),
                        damage_type: DamageType::Fire,
                    })
                    .build(),
            )
            .build();
        let mut showdown: Showdown = Showdown::start(
            Edition::Srd52,
            Showdown::caster_with(
                vec![
                    SpellBuilder::invisibility()
                        .end_triggers(end_triggers)
                        .build(),
                ],
                1,
            ),
            vec![
                (Showdown::CASTER_SIDE, breather, Showdown::cell(11, 10)),
                enemy_at(12),
            ],
            &[4],
        );
        let breather_id: CombatantID = showdown.other_ids[0];
        let enemy_id: CombatantID = showdown.other_ids[1];
        showdown.cast_on(0, 2, &[breather_id]).unwrap();
        showdown.end_turn_of(showdown.caster_id);

        showdown
            .battle
            .submit(Intent::UseSpecialAction {
                combatant_id: breather_id,
                special_action_index: 0,
                aim: ActionAim::Creatures {
                    target_ids: vec![enemy_id],
                },
            })
            .unwrap();

        assert_eq!(
            showdown.is_under(breather_id, "invisibility"),
            is_still_invisible
        );
    }
}

#[test]
fn shield_of_faith_raises_the_armor_class() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(vec![SpellBuilder::shield_of_faith().build()], 1),
        vec![ally_at(11), enemy_at(12)],
        &[],
    );
    let ally_id: CombatantID = showdown.other_ids[0];

    showdown.cast_on(0, 1, &[ally_id]).unwrap();

    assert_eq!(showdown.combatant(ally_id).armor_class(), 12);
    assert!(!showdown.battle.active_turns()[0].has_used_action());
}

#[test]
fn spells_end_on_creatures_that_die() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(vec![SpellBuilder::bless().build()], 1),
        vec![ally_at(11), enemy_at(12)],
        &[],
    );
    let ally_id: CombatantID = showdown.other_ids[0];
    showdown.cast_on(0, 1, &[ally_id]).unwrap();

    showdown.deal_damage(ally_id, 60);

    assert_eq!(showdown.combatant(ally_id).life_state(), LifeState::Dead);
    assert!(
        showdown
            .combatant(ally_id)
            .active_effects()
            .all()
            .is_empty()
    );
    assert!(!showdown.is_concentrating(showdown.caster_id));
}
