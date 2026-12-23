use crate::fixtures::{Showdown, SpellBuilder};
use rules::actions::{ActionAim, ActionOption};
use rules::battlefields::Position;
use rules::combat::{BattleEvent, DungeonMasterCommand, Intent, RuleViolation};
use rules::combatants::{CombatantID, StatBlock};
use rules::rulesets::Edition;
use rules::spells::Spell;

const HIT: u32 = 15;

fn enemy_at(column: u32) -> (u32, StatBlock, Position) {
    (
        Showdown::ENEMY_SIDE,
        Showdown::sturdy("Enemy"),
        Showdown::cell(column, 10),
    )
}

fn against_two(spell: Spell, dice: &[u32]) -> Showdown {
    Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(vec![spell], 1),
        vec![enemy_at(11), enemy_at(12)],
        dice,
    )
}

#[test]
fn a_spell_acts_again_on_later_turns_without_a_slot() {
    let mut showdown: Showdown =
        against_two(SpellBuilder::dancing_blade().build(), &[HIT, 5, HIT, 7]);
    let first_enemy_id: CombatantID = showdown.other_ids[0];
    let second_enemy_id: CombatantID = showdown.other_ids[1];
    showdown.cast_on(0, 1, &[first_enemy_id]).unwrap();
    assert_eq!(showdown.damage_taken_by(first_enemy_id), 5);
    assert_eq!(
        showdown.repeat_on(0, &[first_enemy_id]).unwrap_err(),
        RuleViolation::SpellRepeatsLater {
            combatant_id: showdown.caster_id,
            spell_index: 0,
            round: 2,
        }
    );

    showdown.end_turns_until_the_caster_acts_again();
    showdown.repeat_on(0, &[second_enemy_id]).unwrap();

    assert_eq!(showdown.damage_taken_by(second_enemy_id), 7);
    assert_eq!(showdown.caster().spell_slots().count_at(1), 3);
    assert_eq!(
        showdown.repeat_on(0, &[second_enemy_id]).unwrap_err(),
        RuleViolation::BonusActionAlreadyUsed {
            combatant_id: showdown.caster_id,
        }
    );
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn a_spell_stops_acting_when_its_rounds_are_over() {
    let mut showdown: Showdown = against_two(SpellBuilder::dancing_blade().build(), &[HIT, 5]);
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.cast_on(0, 1, &[enemy_id]).unwrap();
    showdown.end_turns_until_the_caster_acts_again();
    assert!(showdown.is_under(showdown.caster_id, "dancing-blade"));

    showdown.end_turns_until_the_caster_acts_again();

    assert_eq!(
        showdown.repeat_on(0, &[enemy_id]).unwrap_err(),
        RuleViolation::NoSpellToRepeat {
            combatant_id: showdown.caster_id,
            spell_index: 0,
        }
    );
}

#[test]
fn a_spell_stops_acting_with_the_concentration() {
    let mut showdown: Showdown = against_two(SpellBuilder::burning_metal().build(), &[4, 5]);
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.cast_on(0, 1, &[enemy_id]).unwrap();
    showdown.end_turns_until_the_caster_acts_again();
    assert!(showdown.is_concentrating(showdown.caster_id));

    showdown
        .battle
        .submit(Intent::EndConcentration {
            combatant_id: showdown.caster_id,
        })
        .unwrap();

    assert!(!showdown.is_under(showdown.caster_id, "burning-metal"));
    assert!(showdown.repeat_on(0, &[enemy_id]).is_err());
}

#[test]
fn a_spell_bound_to_its_target_only_hurts_that_one_again() {
    let mut showdown: Showdown = against_two(SpellBuilder::burning_metal().build(), &[4, 5, 6, 7]);
    let enemy_id: CombatantID = showdown.other_ids[0];
    let other_enemy_id: CombatantID = showdown.other_ids[1];
    showdown.cast_on(0, 1, &[enemy_id]).unwrap();
    showdown.end_turns_until_the_caster_acts_again();

    assert_eq!(
        showdown.repeat_on(0, &[other_enemy_id]).unwrap_err(),
        RuleViolation::NotAnEarlierTarget {
            target_id: other_enemy_id,
        }
    );
    showdown.repeat_on(0, &[enemy_id]).unwrap();

    assert_eq!(showdown.damage_taken_by(enemy_id), 9 + 13);
}

#[test]
fn a_spell_bound_to_its_target_ends_with_it() {
    let mut showdown: Showdown = against_two(SpellBuilder::burning_metal().build(), &[4, 5]);
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.cast_on(0, 1, &[enemy_id]).unwrap();

    showdown.deal_damage(enemy_id, 60);

    assert!(!showdown.is_concentrating(showdown.caster_id));
    assert!(!showdown.is_under(showdown.caster_id, "burning-metal"));
}

#[test]
fn a_mark_moves_on_once_its_target_has_fallen() {
    let mut showdown: Showdown = against_two(SpellBuilder::quarry().build(), &[]);
    let enemy_id: CombatantID = showdown.other_ids[0];
    let other_enemy_id: CombatantID = showdown.other_ids[1];
    showdown.cast_on(0, 1, &[enemy_id]).unwrap();
    showdown.end_turns_until_the_caster_acts_again();
    assert_eq!(
        showdown.repeat_on(0, &[other_enemy_id]).unwrap_err(),
        RuleViolation::EarlierTargetStanding {
            target_id: enemy_id,
        }
    );

    showdown.deal_damage(enemy_id, 60);
    assert!(showdown.is_concentrating(showdown.caster_id));
    showdown.repeat_on(0, &[other_enemy_id]).unwrap();

    assert!(showdown.is_under(other_enemy_id, "quarry"));
    assert!(!showdown.is_under(enemy_id, "quarry"));
    assert_eq!(showdown.caster().spell_slots().count_at(1), 3);
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn a_blade_is_evoked_first_and_strikes_in_the_same_turn() {
    let mut showdown: Showdown = against_two(
        SpellBuilder::draining_blade().idle_when_cast().build(),
        &[HIT, 5, 5, 5],
    );
    let caster_id: CombatantID = showdown.caster_id;
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.deal_damage(caster_id, 20);
    assert_eq!(
        showdown.cast_on(0, 1, &[enemy_id]).unwrap_err(),
        RuleViolation::WrongAim {
            combatant_id: caster_id,
            action_option: ActionOption::Spell { spell_index: 0 },
        }
    );

    showdown.cast(0, 1, ActionAim::Oneself).unwrap();
    assert_eq!(showdown.damage_taken_by(enemy_id), 0);
    showdown.repeat_on(0, &[enemy_id]).unwrap();

    assert_eq!(showdown.damage_taken_by(enemy_id), 15);
    assert_eq!(showdown.damage_taken_by(caster_id), 20 - 7);
    assert!(showdown.battle.active_turns()[0].has_used_action());
}

#[test]
fn a_spell_can_be_cast_without_acting_yet() {
    let mut showdown: Showdown = against_two(SpellBuilder::dancing_blade().build(), &[]);

    let events: Vec<BattleEvent> = showdown.cast(0, 1, ActionAim::Oneself).unwrap();

    assert!(Showdown::attack_rolls_in(&events).is_empty());
    assert!(showdown.is_under(showdown.caster_id, "dancing-blade"));
}

#[test]
fn the_dungeon_master_lets_a_spell_act_again_at_any_time() {
    let mut showdown: Showdown =
        against_two(SpellBuilder::dancing_blade().build(), &[HIT, 5, HIT, 7]);
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.cast_on(0, 1, &[enemy_id]).unwrap();

    showdown.command(DungeonMasterCommand::ActFreely {
        intent: Intent::RepeatSpell {
            caster_id: showdown.caster_id,
            spell_index: 0,
            aim: ActionAim::Creatures {
                target_ids: vec![enemy_id],
            },
        },
    });

    assert_eq!(showdown.damage_taken_by(enemy_id), 5 + 7);
}

#[test]
fn some_spells_only_grow_every_two_slot_levels() {
    let spell: Spell = SpellBuilder::dancing_blade().upgraded_every(2).build();
    let mut showdown: Showdown = against_two(spell, &[HIT, 5, HIT, 5, 6]);
    let enemy_id: CombatantID = showdown.other_ids[0];
    let other_enemy_id: CombatantID = showdown.other_ids[1];

    showdown.cast_on(0, 2, &[enemy_id]).unwrap();
    showdown.end_turns_until_the_caster_acts_again();
    showdown.cast_on(0, 3, &[other_enemy_id]).unwrap();

    assert_eq!(showdown.damage_taken_by(enemy_id), 5);
    assert_eq!(showdown.damage_taken_by(other_enemy_id), 11);
}
