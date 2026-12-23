use crate::fixtures::{Showdown, SpecialActionBuilder, SpellBuilder};
use rules::actions::ActionAim;
use rules::battlefields::Position;
use rules::combat::{BattleEvent, Intent, RuleViolation};
use rules::combatants::{Ability, CombatantID, StatBlock};
use rules::conditions::Condition;
use rules::effects::{Effect, EffectDuration};
use rules::rulesets::Edition;
use rules::spells::Spell;

const HIT: u32 = 15;
const FAILED_SAVE: u32 = 3;
const SUCCESSFUL_SAVE: u32 = 18;

fn blessing_caster(
    edition: Edition,
    other_spells: Vec<Spell>,
    others: Vec<(u32, StatBlock, Position)>,
    dice: &[u32],
) -> Showdown {
    let mut spells: Vec<Spell> = vec![SpellBuilder::shield_of_faith().build()];
    spells.extend(other_spells);
    let mut showdown: Showdown =
        Showdown::start(edition, Showdown::caster_with(spells, 5), others, dice);
    let caster_id: CombatantID = showdown.caster_id;
    showdown.cast_on(0, 1, &[caster_id]).unwrap();
    assert!(showdown.is_concentrating(caster_id));
    showdown
}

fn enemy_at(column: u32) -> (u32, StatBlock, Position) {
    (
        Showdown::ENEMY_SIDE,
        Showdown::sturdy("Enemy"),
        Showdown::cell(column, 10),
    )
}

fn concentration_difficulty_classes_in(events: &[BattleEvent]) -> Vec<u32> {
    let mut difficulty_classes: Vec<u32> = Vec::new();
    for event in events {
        if let BattleEvent::SavingThrowRolled { saving_throw, .. } = event
            && saving_throw.ability == Ability::Constitution
        {
            difficulty_classes.push(saving_throw.difficulty_class);
        }
    }
    difficulty_classes
}

#[test]
fn damage_tests_concentration() {
    for (saving_throw_roll, is_still_concentrating) in [(9, false), (10, true)] {
        let mut showdown: Showdown = blessing_caster(
            Edition::Srd52,
            Vec::new(),
            vec![enemy_at(11)],
            &[HIT, 1, saving_throw_roll],
        );
        let caster_id: CombatantID = showdown.caster_id;
        let enemy_id: CombatantID = showdown.other_ids[0];
        showdown.end_turn_of(caster_id);

        let events: Vec<BattleEvent> = showdown.attack_with(enemy_id, caster_id);

        assert_eq!(concentration_difficulty_classes_in(&events), vec![10]);
        assert_eq!(showdown.is_concentrating(caster_id), is_still_concentrating);
        assert_eq!(
            showdown.is_under(caster_id, "shield-of-faith"),
            is_still_concentrating
        );
        showdown.assert_replay_matches(Edition::Srd52);
    }
}

#[test]
fn an_attack_made_by_a_special_action_tests_concentration_once() {
    let slam: SpecialActionBuilder = SpecialActionBuilder::new("Slam").effect(Effect::MakeAttack {
        attack_name: String::from("Longsword"),
    });
    let mut enemy: (u32, StatBlock, Position) = enemy_at(11);
    enemy.1.special_actions.push(slam.build());
    let mut showdown: Showdown = blessing_caster(
        Edition::Srd52,
        Vec::new(),
        vec![enemy],
        &[HIT, 1, SUCCESSFUL_SAVE],
    );
    let caster_id: CombatantID = showdown.caster_id;
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.end_turn_of(caster_id);

    let events: Vec<BattleEvent> = showdown
        .battle
        .submit(Intent::UseSpecialAction {
            combatant_id: enemy_id,
            special_action_index: 0,
            aim: ActionAim::Creatures {
                target_ids: vec![caster_id],
            },
        })
        .unwrap();

    assert_eq!(concentration_difficulty_classes_in(&events), vec![10]);
    assert!(showdown.is_concentrating(caster_id));
}

#[test]
fn a_hit_that_does_no_damage_does_not_test_concentration() {
    let mut showdown: Showdown =
        blessing_caster(Edition::Srd52, Vec::new(), vec![enemy_at(11)], &[2]);
    let caster_id: CombatantID = showdown.caster_id;
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.end_turn_of(caster_id);

    let events: Vec<BattleEvent> = showdown.attack_with(enemy_id, caster_id);

    assert!(concentration_difficulty_classes_in(&events).is_empty());
    assert!(showdown.is_concentrating(caster_id));
}

#[test]
fn heavy_damage_raises_the_difficulty_up_to_thirty_in_2024() {
    for (edition, damage, expected_difficulty_class) in [
        (Edition::Srd51, 21, 10),
        (Edition::Srd51, 22, 11),
        (Edition::Srd51, 90, 45),
        (Edition::Srd52, 59, 29),
        (Edition::Srd52, 60, 30),
        (Edition::Srd52, 90, 30),
    ] {
        assert_eq!(
            edition
                .create_ruleset()
                .concentration_difficulty_class(damage),
            expected_difficulty_class,
            "{damage} damage"
        );
    }
}

#[test]
fn an_area_tests_concentration_after_every_target_has_rolled() {
    let mut showdown: Showdown = blessing_caster(
        Edition::Srd52,
        vec![SpellBuilder::fireball().build()],
        vec![enemy_at(12)],
        &[
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            FAILED_SAVE,
            FAILED_SAVE,
            FAILED_SAVE,
        ],
    );
    let caster_id: CombatantID = showdown.caster_id;
    let center: Position = Showdown::cell(11, 10);
    showdown.end_turns_until_the_caster_acts_again();

    let events: Vec<BattleEvent> = showdown.cast(1, 3, ActionAim::Point { center }).unwrap();

    let mut order: Vec<Ability> = Vec::new();
    for event in &events {
        if let BattleEvent::SavingThrowRolled { saving_throw, .. } = event {
            order.push(saving_throw.ability);
        }
    }
    assert_eq!(
        order,
        vec![
            Ability::Dexterity,
            Ability::Dexterity,
            Ability::Constitution
        ]
    );
    assert!(!showdown.is_concentrating(caster_id));
}

#[test]
fn an_incapacitated_caster_stops_concentrating() {
    let mut showdown: Showdown =
        blessing_caster(Edition::Srd52, Vec::new(), vec![enemy_at(11)], &[]);
    let caster_id: CombatantID = showdown.caster_id;

    showdown.apply_condition(caster_id, Condition::Stunned);

    assert!(!showdown.is_concentrating(caster_id));
    assert!(!showdown.is_under(caster_id, "shield-of-faith"));
}

#[test]
fn a_new_concentration_spell_ends_the_old_one() {
    let mut showdown: Showdown = blessing_caster(
        Edition::Srd52,
        vec![SpellBuilder::bless().build()],
        vec![enemy_at(11)],
        &[],
    );
    let caster_id: CombatantID = showdown.caster_id;
    showdown.end_turns_until_the_caster_acts_again();

    showdown.cast_on(1, 1, &[caster_id]).unwrap();

    assert!(!showdown.is_under(caster_id, "shield-of-faith"));
    assert!(showdown.is_under(caster_id, "bless"));
}

#[test]
fn a_spell_without_concentration_leaves_it_alone() {
    let mut showdown: Showdown = blessing_caster(
        Edition::Srd52,
        vec![SpellBuilder::sacred_flame().build()],
        vec![enemy_at(12)],
        &[1, 1, SUCCESSFUL_SAVE],
    );
    let caster_id: CombatantID = showdown.caster_id;
    let enemy_id: CombatantID = showdown.other_ids[0];

    showdown.cast_on(1, 0, &[enemy_id]).unwrap();

    assert!(showdown.is_under(caster_id, "shield-of-faith"));
}

#[test]
fn concentration_ends_at_will_but_only_when_there_is_some() {
    let mut showdown: Showdown =
        blessing_caster(Edition::Srd52, Vec::new(), vec![enemy_at(11)], &[]);
    let caster_id: CombatantID = showdown.caster_id;
    let end_concentration: Intent = Intent::EndConcentration {
        combatant_id: caster_id,
    };

    showdown.battle.submit(end_concentration.clone()).unwrap();

    assert!(!showdown.is_under(caster_id, "shield-of-faith"));
    assert_eq!(
        showdown.battle.submit(end_concentration),
        Err(RuleViolation::NotConcentrating {
            combatant_id: caster_id
        })
    );
}

#[test]
fn a_concentration_spell_lasts_as_many_rounds_as_it_says() {
    let short_shield: Spell = SpellBuilder::shield_of_faith()
        .duration(EffectDuration::Concentration { rounds: 2 })
        .build();
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(vec![short_shield], 1),
        vec![enemy_at(11)],
        &[],
    );
    let caster_id: CombatantID = showdown.caster_id;
    showdown.cast_on(0, 1, &[caster_id]).unwrap();

    showdown.end_turns_until_the_caster_acts_again();
    assert!(showdown.is_concentrating(caster_id));
    showdown.end_turns_until_the_caster_acts_again();
    assert!(!showdown.is_concentrating(caster_id));
    assert_eq!(showdown.caster().armor_class(), 10);
}
