mod fixtures;

use fixtures::{Showdown, SpellBuilder, StatBlockBuilder};
use rules::actions::ActionAim;
use rules::attacks::AttackOutcome;
use rules::combat::{BattleEvent, Intent, RuleViolation};
use rules::combatants::{CombatantID, StatBlock};
use rules::conditions::Condition;
use rules::dice::D20Roll;
use rules::rulesets::Edition;
use rules::spells::{Spell, SpellSlots};

const NARROW_HIT: u32 = 12;
const BIG_HIT: u32 = 17;

fn shielded(name: &str) -> StatBlock {
    let mut stat_block: StatBlock =
        Showdown::caster_with(vec![SpellBuilder::shield().build()], 1).build();
    stat_block.name = String::from(name);
    stat_block
}

fn attacked_by(edition: Edition, spells: Vec<Spell>, dice: &[u32]) -> Showdown {
    Showdown::start(
        edition,
        Showdown::caster_with(spells, 5),
        vec![(
            Showdown::ENEMY_SIDE,
            shielded("Mage"),
            Showdown::cell(11, 10),
        )],
        dice,
    )
}

#[test]
fn shield_turns_a_narrow_hit_into_a_miss() {
    let mut showdown: Showdown = attacked_by(Edition::Srd52, Vec::new(), &[NARROW_HIT]);
    let caster_id: CombatantID = showdown.caster_id;
    let mage_id: CombatantID = showdown.other_ids[0];

    showdown.attack_with(caster_id, mage_id);
    assert!(showdown.battle.interrupted_action().is_some());
    assert_eq!(showdown.damage_taken_by(mage_id), 0);
    showdown.assert_replay_matches(Edition::Srd52);

    let events: Vec<BattleEvent> = showdown.react_with(mage_id, 0, 1).unwrap();

    assert!(showdown.battle.interrupted_action().is_none());
    assert_eq!(showdown.damage_taken_by(mage_id), 0);
    assert_eq!(showdown.combatant(mage_id).armor_class(), 15);
    assert_eq!(showdown.combatant(mage_id).spell_slots().count_at(1), 3);
    assert!(events.iter().any(|event: &BattleEvent| matches!(
        event,
        BattleEvent::AttackResumed {
            outcome: AttackOutcome::Miss,
            target_armor_class: 15,
            ..
        }
    )));
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn shield_does_not_stop_a_hit_that_beats_it() {
    let mut showdown: Showdown = attacked_by(Edition::Srd52, Vec::new(), &[BIG_HIT, 4]);
    let caster_id: CombatantID = showdown.caster_id;
    let mage_id: CombatantID = showdown.other_ids[0];
    showdown.attack_with(caster_id, mage_id);

    showdown.react_with(mage_id, 0, 1).unwrap();

    assert_eq!(showdown.damage_taken_by(mage_id), 7);
}

#[test]
fn declining_lets_the_hit_land() {
    let mut showdown: Showdown = attacked_by(Edition::Srd52, Vec::new(), &[NARROW_HIT, 4]);
    let caster_id: CombatantID = showdown.caster_id;
    let mage_id: CombatantID = showdown.other_ids[0];
    showdown.attack_with(caster_id, mage_id);

    assert_eq!(
        showdown.battle.submit(Intent::EndTurn {
            combatant_id: caster_id
        }),
        Err(RuleViolation::WaitingForReaction {
            reactor_id: mage_id
        })
    );
    showdown
        .battle
        .submit(Intent::DeclineReaction {
            combatant_id: mage_id,
        })
        .unwrap();

    assert_eq!(showdown.damage_taken_by(mage_id), 7);
    assert_eq!(showdown.combatant(mage_id).spell_slots().count_at(1), 4);
}

#[test]
fn shield_lasts_until_the_next_turn_of_its_caster_starts() {
    let mut showdown: Showdown = attacked_by(Edition::Srd52, Vec::new(), &[NARROW_HIT]);
    let caster_id: CombatantID = showdown.caster_id;
    let mage_id: CombatantID = showdown.other_ids[0];
    showdown.attack_with(caster_id, mage_id);
    showdown.react_with(mage_id, 0, 1).unwrap();
    assert_eq!(showdown.combatant(mage_id).armor_class(), 15);

    showdown.end_turn_of(caster_id);

    assert_eq!(showdown.combatant(mage_id).armor_class(), 10);
}

#[test]
fn shield_blocks_every_dart_of_magic_missile() {
    for edition in [Edition::Srd51, Edition::Srd52] {
        let mut showdown: Showdown = attacked_by(
            edition,
            vec![SpellBuilder::magic_missile().build()],
            &[4, 4, 4],
        );
        let mage_id: CombatantID = showdown.other_ids[0];
        showdown
            .cast_on(0, 1, &[mage_id, mage_id, mage_id])
            .unwrap();
        assert!(showdown.battle.interrupted_action().is_some());

        let events: Vec<BattleEvent> = showdown.react_with(mage_id, 0, 1).unwrap();

        assert_eq!(showdown.damage_taken_by(mage_id), 0);
        assert!(events.iter().any(|event: &BattleEvent| matches!(
            event,
            BattleEvent::SpellBlocked { target_id, .. } if *target_id == mage_id
        )));
    }
}

#[test]
fn shield_against_the_first_ray_also_covers_the_later_ones() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(vec![SpellBuilder::scorching_ray().build()], 5),
        vec![(
            Showdown::ENEMY_SIDE,
            shielded("Mage"),
            Showdown::cell(15, 10),
        )],
        &[6, 6, 18, 3, 3],
    );
    let mage_id: CombatantID = showdown.other_ids[0];
    showdown
        .cast_on(0, 2, &[mage_id, mage_id, mage_id])
        .unwrap();
    assert!(showdown.battle.interrupted_action().is_some());

    let events: Vec<BattleEvent> = showdown.react_with(mage_id, 0, 1).unwrap();

    assert_eq!(
        Showdown::attack_rolls_in(&events),
        vec![
            (D20Roll::Normal { die_result: 6 }, 11, AttackOutcome::Miss),
            (D20Roll::Normal { die_result: 18 }, 23, AttackOutcome::Hit),
        ]
    );
    assert_eq!(showdown.damage_taken_by(mage_id), 6);
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn a_reaction_spell_can_answer_an_opportunity_attack() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(vec![SpellBuilder::shield().build()], 1),
        vec![(
            Showdown::ENEMY_SIDE,
            Showdown::sturdy("Guard"),
            Showdown::cell(11, 10),
        )],
        &[NARROW_HIT],
    );
    let caster_id: CombatantID = showdown.caster_id;
    let guard_id: CombatantID = showdown.other_ids[0];
    showdown
        .battle
        .submit(Intent::Move {
            combatant_id: caster_id,
            waypoints: vec![Showdown::cell(9, 10), Showdown::cell(8, 10)],
        })
        .unwrap();
    showdown
        .battle
        .submit(Intent::TakeOpportunityAttack {
            combatant_id: guard_id,
            attack_index: 0,
        })
        .unwrap();
    assert!(showdown.battle.interrupted_action().is_some());
    assert!(showdown.battle.interrupted_move().is_some());
    showdown.assert_replay_matches(Edition::Srd52);

    showdown.react_with(caster_id, 0, 1).unwrap();

    assert_eq!(showdown.damage_taken_by(caster_id), 0);
    assert_eq!(showdown.caster().position(), Showdown::cell(8, 10));
    assert!(showdown.battle.interrupted_move().is_none());
}

#[test]
fn a_reactor_who_can_no_longer_react_loses_the_offer() {
    let mut showdown: Showdown = attacked_by(Edition::Srd52, Vec::new(), &[NARROW_HIT, 4, 4]);
    let caster_id: CombatantID = showdown.caster_id;
    let mage_id: CombatantID = showdown.other_ids[0];
    showdown.attack_with(caster_id, mage_id);

    showdown.apply_condition(mage_id, Condition::Incapacitated);

    assert!(showdown.battle.interrupted_action().is_none());
    assert_eq!(showdown.damage_taken_by(mage_id), 7);
}

#[test]
fn nothing_is_offered_without_a_slot_a_reaction_or_a_matching_spell() {
    let slotless: StatBlock = {
        let mut stat_block: StatBlock = shielded("Spent Mage");
        if let Some(spellcasting) = &mut stat_block.spellcasting {
            spellcasting.spell_slots = SpellSlots::from_first_level(&[0]);
        }
        stat_block
    };
    for target in [
        slotless,
        StatBlockBuilder::new("Fighter").hit_points(40).build(),
    ] {
        let mut showdown: Showdown = Showdown::start(
            Edition::Srd52,
            Showdown::caster_with(Vec::new(), 1),
            vec![(Showdown::ENEMY_SIDE, target, Showdown::cell(11, 10))],
            &[NARROW_HIT, 4],
        );
        let target_id: CombatantID = showdown.other_ids[0];

        showdown.attack_with(showdown.caster_id, target_id);

        assert!(showdown.battle.interrupted_action().is_none());
        assert_eq!(showdown.damage_taken_by(target_id), 7);
    }
}

#[test]
fn a_reaction_spell_cannot_be_cast_on_a_turn_or_without_an_offer() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(
            vec![
                SpellBuilder::shield().build(),
                SpellBuilder::fire_bolt().build(),
            ],
            1,
        ),
        vec![(
            Showdown::ENEMY_SIDE,
            Showdown::sturdy("Guard"),
            Showdown::cell(11, 10),
        )],
        &[NARROW_HIT],
    );
    let caster_id: CombatantID = showdown.caster_id;
    let guard_id: CombatantID = showdown.other_ids[0];
    assert_eq!(
        showdown.cast(0, 1, ActionAim::Oneself),
        Err(RuleViolation::OnlyCastAsReaction {
            combatant_id: caster_id,
            spell_index: 0,
        })
    );
    assert_eq!(
        showdown.react_with(caster_id, 0, 1),
        Err(RuleViolation::NoReactionOffered {
            combatant_id: caster_id
        })
    );

    showdown.end_turn_of(caster_id);
    showdown.attack_with(guard_id, caster_id);
    assert_eq!(
        showdown.react_with(caster_id, 1, 0),
        Err(RuleViolation::SpellNotOffered {
            combatant_id: caster_id,
            spell_index: 1,
        })
    );
}

#[test]
fn shield_after_a_leveled_spell_on_the_same_turn_depends_on_the_edition() {
    for (edition, is_offered) in [(Edition::Srd51, true), (Edition::Srd52, false)] {
        let mut showdown: Showdown = Showdown::start(
            edition,
            Showdown::caster_with(
                vec![
                    SpellBuilder::inflict_wounds().build(),
                    SpellBuilder::shield().build(),
                ],
                1,
            ),
            vec![(
                Showdown::ENEMY_SIDE,
                Showdown::sturdy("Guard"),
                Showdown::cell(11, 10),
            )],
            &[2, NARROW_HIT, 1],
        );
        let caster_id: CombatantID = showdown.caster_id;
        let guard_id: CombatantID = showdown.other_ids[0];
        showdown.cast_on(0, 1, &[guard_id]).unwrap();
        showdown
            .battle
            .submit(Intent::Move {
                combatant_id: caster_id,
                waypoints: vec![Showdown::cell(9, 10)],
            })
            .unwrap();
        showdown
            .battle
            .submit(Intent::TakeOpportunityAttack {
                combatant_id: guard_id,
                attack_index: 0,
            })
            .unwrap();

        assert_eq!(
            showdown.battle.interrupted_action().is_some(),
            is_offered,
            "{edition:?}"
        );
    }
}
