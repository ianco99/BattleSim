mod fixtures;

use fixtures::{Showdown, SpecialActionBuilder, StatBlockBuilder};
use rules::actions::{ActionAim, ActionTargeting, BasicAction, SpecialActionCost};
use rules::attacks::{AttackOutcome, AttackRange, DamageType};
use rules::battlefields::{AreaShape, Position};
use rules::combat::{BattleEvent, Intent, RuleViolation};
use rules::combatants::{Ability, CombatantID, CreatureTrait, LifeState, SavingThrow, StatBlock};
use rules::conditions::{Condition, ConditionDuration, ConditionKind};
use rules::dice::{AdvantageState, DiceExpression};
use rules::effects::Effect;
use rules::rulesets::Edition;

const HIT: u32 = 15;
const EDITION: Edition = Edition::Srd52;

fn dice(text: &str) -> DiceExpression {
    DiceExpression::parse(text).unwrap()
}

fn hero() -> StatBlockBuilder {
    StatBlockBuilder::new("Hero").hit_points(60)
}

fn on_side(side: u32, stat_block: StatBlock, column: u32) -> (u32, StatBlock, Position) {
    (side, stat_block, Showdown::cell(column, 10))
}

fn enemy_at(column: u32) -> (u32, StatBlock, Position) {
    on_side(Showdown::ENEMY_SIDE, Showdown::sturdy("Enemy"), column)
}

fn friend_at(column: u32) -> (u32, StatBlock, Position) {
    on_side(Showdown::CASTER_SIDE, Showdown::sturdy("Friend"), column)
}

fn sneak_attack() -> CreatureTrait {
    CreatureTrait::SneakAttack { dice: dice("2d6") }
}

#[test]
fn a_sneak_attack_needs_an_ally_next_to_the_target_or_advantage() {
    for (friend_column, is_target_prone, attack_dice, expected_damage) in [
        (12, false, vec![HIT, 1, 6, 5], 4 + 11),
        (20, false, vec![HIT, 1], 4),
        (20, true, vec![HIT, 2, 1, 6, 5], 4 + 11),
    ] {
        let mut showdown: Showdown = Showdown::start(
            EDITION,
            hero().finesse_attack().creature_trait(sneak_attack()),
            vec![friend_at(friend_column), enemy_at(11)],
            &attack_dice,
        );
        let enemy_id: CombatantID = showdown.other_ids[1];
        if is_target_prone {
            showdown.apply_condition(enemy_id, Condition::Prone);
        }

        showdown.attack_with(showdown.caster_id, enemy_id);

        assert_eq!(showdown.damage_taken_by(enemy_id), expected_damage);
    }
}

#[test]
fn a_sneak_attack_happens_once_per_turn_and_only_with_a_fitting_weapon() {
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero()
            .finesse_attack()
            .multiattack_part(&["Longsword"], 2)
            .creature_trait(sneak_attack()),
        vec![friend_at(12), enemy_at(11)],
        &[HIT, 1, 6, 5, HIT, 1],
    );
    let enemy_id: CombatantID = showdown.other_ids[1];
    showdown.attack_with(showdown.caster_id, enemy_id);
    showdown.attack_with(showdown.caster_id, enemy_id);
    assert_eq!(showdown.damage_taken_by(enemy_id), 4 + 11 + 4);

    let mut clumsy: Showdown = Showdown::start(
        EDITION,
        hero().creature_trait(sneak_attack()),
        vec![friend_at(12), enemy_at(11)],
        &[HIT, 1],
    );
    clumsy.attack_with(clumsy.caster_id, clumsy.other_ids[1]);
    assert_eq!(clumsy.damage_taken_by(clumsy.other_ids[1]), 4);
}

#[test]
fn a_critical_hit_doubles_the_sneak_attack_dice() {
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero().finesse_attack().creature_trait(sneak_attack()),
        vec![friend_at(12), enemy_at(11)],
        &[20, 1, 1, 2, 2, 2, 2],
    );
    let enemy_id: CombatantID = showdown.other_ids[1];
    showdown.attack_with(showdown.caster_id, enemy_id);
    assert_eq!(showdown.damage_taken_by(enemy_id), 5 + 8);
}

#[test]
fn champions_crit_on_lower_rolls() {
    for (lowest_roll, die_result, expected_outcome) in [
        (19, 19, AttackOutcome::CriticalHit),
        (19, 18, AttackOutcome::Hit),
        (18, 18, AttackOutcome::CriticalHit),
    ] {
        let mut showdown: Showdown = Showdown::start(
            EDITION,
            hero().creature_trait(CreatureTrait::ImprovedCritical { lowest_roll }),
            vec![enemy_at(11)],
            &[die_result, 1, 1],
        );
        let events: Vec<BattleEvent> =
            showdown.attack_with(showdown.caster_id, showdown.other_ids[0]);
        assert_eq!(Showdown::attack_rolls_in(&events)[0].2, expected_outcome);
    }
}

#[test]
fn a_brutal_critical_adds_undoubled_dice_to_melee_only() {
    for (range, expected_damage) in [
        (AttackRange::Melee { reach_in_feet: 10 }, 3 + 1 + 1 + 8),
        (
            AttackRange::Ranged {
                normal_range_in_feet: 60,
                long_range_in_feet: 120,
            },
            3 + 1 + 1,
        ),
    ] {
        let mut showdown: Showdown = Showdown::start(
            EDITION,
            hero()
                .attack_range(range)
                .creature_trait(CreatureTrait::BrutalCritical { additional_dice: 1 }),
            vec![enemy_at(12)],
            &[20, 8, 1, 1],
        );
        let enemy_id: CombatantID = showdown.other_ids[0];
        if range.is_ranged() {
            showdown = Showdown::start(
                EDITION,
                hero()
                    .attack_range(range)
                    .creature_trait(CreatureTrait::BrutalCritical { additional_dice: 1 }),
                vec![enemy_at(12)],
                &[20, 1, 1],
            );
        }
        showdown.attack_with(showdown.caster_id, enemy_id);
        assert_eq!(showdown.damage_taken_by(enemy_id), expected_damage);
    }
}

fn blast(difficulty_class: u32) -> SpecialActionBuilder {
    SpecialActionBuilder::new("Blast")
        .targeting(ActionTargeting::Area {
            shape: AreaShape::Emanation { radius_in_feet: 10 },
            is_sparing_allies: false,
        })
        .effect(Effect::RequireSavingThrow {
            saving_throw: SavingThrow {
                ability: Ability::Dexterity,
                difficulty_class,
            },
            failure_effects: vec![Effect::Damage {
                dice: dice("4d6"),
                damage_type: DamageType::Fire,
            }],
            is_damage_halved_on_success: true,
        })
}

#[test]
fn evasion_turns_half_damage_into_none_and_full_damage_into_half() {
    for (saving_throw_roll, expected_damage) in [(18, 0), (3, 8)] {
        let mut showdown: Showdown = Showdown::start(
            EDITION,
            hero().special_action(blast(12).build()),
            vec![on_side(
                Showdown::ENEMY_SIDE,
                hero().creature_trait(CreatureTrait::Evasion).build(),
                11,
            )],
            &[4, 4, 4, 4, saving_throw_roll],
        );
        showdown.use_on_oneself(0).unwrap();
        assert_eq!(
            showdown.damage_taken_by(showdown.other_ids[0]),
            expected_damage
        );
    }
}

#[test]
fn a_lucky_creature_rolls_a_natural_one_again() {
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero().creature_trait(CreatureTrait::Lucky),
        vec![enemy_at(11)],
        &[1, HIT, 2],
    );
    let events: Vec<BattleEvent> = showdown.attack_with(showdown.caster_id, showdown.other_ids[0]);
    assert_eq!(Showdown::attack_rolls_in(&events)[0].2, AttackOutcome::Hit);
}

#[test]
fn relentless_endurance_saves_its_owner_once() {
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero()
            .makes_death_saving_throws()
            .creature_trait(CreatureTrait::RelentlessEndurance)
            .resource("Relentless Endurance", 1),
        vec![enemy_at(11)],
        &[],
    );
    showdown.deal_damage(showdown.caster_id, 70);
    assert_eq!(showdown.caster().hit_points().current(), 1);
    assert_eq!(showdown.caster().life_state(), LifeState::Alive);

    showdown.deal_damage(showdown.caster_id, 5);
    assert!(showdown.caster().is_down());
    showdown.assert_replay_matches(EDITION);
}

fn does_the_aura_save_from_a_trip(
    aura_side: u32,
    friend_column: u32,
    is_owner_unconscious: bool,
) -> bool {
    let trip: SpecialActionBuilder =
        SpecialActionBuilder::new("Trip")
            .range(60)
            .effect(Effect::RequireSavingThrow {
                saving_throw: SavingThrow {
                    ability: Ability::Strength,
                    difficulty_class: 12,
                },
                failure_effects: vec![Effect::ApplyCondition {
                    condition: ConditionKind::Prone,
                    duration: ConditionDuration::UntilRemoved,
                }],
                is_damage_halved_on_success: false,
            });
    let aura_owner: StatBlock = hero()
        .creature_trait(CreatureTrait::AuraOfProtection {
            bonus: 3,
            radius_in_feet: 10,
        })
        .build();
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero().special_action(trip.build()),
        vec![
            on_side(aura_side, aura_owner, 20),
            on_side(
                Showdown::ENEMY_SIDE,
                Showdown::sturdy("Friend"),
                friend_column,
            ),
        ],
        &[10],
    );
    let aura_owner_id: CombatantID = showdown.other_ids[0];
    let friend_id: CombatantID = showdown.other_ids[1];
    if is_owner_unconscious {
        showdown.apply_condition(aura_owner_id, Condition::Unconscious);
    }
    showdown
        .use_special_action(
            showdown.caster_id,
            0,
            ActionAim::Creatures {
                target_ids: vec![friend_id],
            },
        )
        .unwrap();
    !showdown.has_condition(friend_id, Condition::Prone)
}

#[test]
fn an_aura_strengthens_the_saves_of_allies_close_to_its_owner() {
    assert!(does_the_aura_save_from_a_trip(
        Showdown::ENEMY_SIDE,
        18,
        false
    ));
    assert!(!does_the_aura_save_from_a_trip(
        Showdown::ENEMY_SIDE,
        17,
        false
    ));
    assert!(!does_the_aura_save_from_a_trip(
        Showdown::CASTER_SIDE,
        18,
        false
    ));
    assert!(!does_the_aura_save_from_a_trip(
        Showdown::ENEMY_SIDE,
        18,
        true
    ));
}

#[test]
fn some_creatures_only_regenerate_below_half_of_their_hit_points() {
    for (damage_amount, expected_damage) in [(20, 20), (40, 30)] {
        let mut showdown: Showdown = Showdown::start(
            EDITION,
            hero().creature_trait(CreatureTrait::Regeneration {
                amount: 10,
                stopped_by: Vec::new(),
                is_only_below_half: true,
            }),
            vec![enemy_at(11)],
            &[],
        );
        showdown.deal_damage(showdown.caster_id, damage_amount);
        showdown.end_turns_until_the_caster_acts_again();
        assert_eq!(
            showdown.damage_taken_by(showdown.caster_id),
            expected_damage
        );
    }
}

#[test]
fn regeneration_heals_each_turn_unless_the_right_damage_stopped_it() {
    let regeneration: CreatureTrait = CreatureTrait::Regeneration {
        amount: 10,
        stopped_by: vec![DamageType::Force],
        is_only_below_half: false,
    };
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero().creature_trait(regeneration.clone()),
        vec![enemy_at(11)],
        &[HIT, 5, HIT, 5],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.end_turn_of(showdown.caster_id);
    showdown.attack_with(enemy_id, showdown.caster_id);
    showdown.end_turn_of(enemy_id);
    assert_eq!(showdown.damage_taken_by(showdown.caster_id), 0);

    showdown.end_turn_of(showdown.caster_id);
    showdown.deal_damage(showdown.caster_id, 30);
    showdown.end_turn_of(enemy_id);
    assert_eq!(showdown.damage_taken_by(showdown.caster_id), 30);

    showdown.end_turns_until_the_caster_acts_again();
    assert_eq!(showdown.damage_taken_by(showdown.caster_id), 20);
    showdown.assert_replay_matches(EDITION);
}

#[test]
fn traits_give_advantage_on_the_saving_throws_they_name() {
    for (creature_trait, expected_state) in [
        (
            CreatureTrait::SavingThrowAdvantage {
                ability: Ability::Dexterity,
                is_only_against_magic: false,
            },
            AdvantageState::Advantage,
        ),
        (
            CreatureTrait::SavingThrowAdvantage {
                ability: Ability::Dexterity,
                is_only_against_magic: true,
            },
            AdvantageState::Normal,
        ),
        (
            CreatureTrait::SavingThrowAdvantage {
                ability: Ability::Wisdom,
                is_only_against_magic: false,
            },
            AdvantageState::Normal,
        ),
        (CreatureTrait::MagicResistance, AdvantageState::Normal),
    ] {
        let mut showdown: Showdown = Showdown::start(
            EDITION,
            hero().special_action(blast(12).build()),
            vec![on_side(
                Showdown::ENEMY_SIDE,
                hero().creature_trait(creature_trait).build(),
                11,
            )],
            &[1, 1, 1, 1, 15, 15],
        );
        let events: Vec<BattleEvent> = showdown.use_on_oneself(0).unwrap();
        for event in &events {
            if let BattleEvent::SavingThrowRolled {
                saving_throw_roll, ..
            } = event
            {
                assert_eq!(saving_throw_roll.advantage_state(), expected_state);
            }
        }
    }
}

#[test]
fn a_flying_retreat_provokes_nothing_with_flyby() {
    for (creature_trait, is_interrupted) in
        [(CreatureTrait::Flyby, false), (CreatureTrait::Lucky, true)]
    {
        let mut showdown: Showdown = Showdown::start(
            EDITION,
            hero().creature_trait(creature_trait),
            vec![enemy_at(11)],
            &[],
        );
        showdown
            .battle
            .submit(Intent::Move {
                combatant_id: showdown.caster_id,
                waypoints: vec![Showdown::cell(6, 10)],
            })
            .unwrap();
        assert_eq!(showdown.battle.interrupted_move().is_some(), is_interrupted);
    }
}

#[test]
fn extra_damage_happens_once_per_turn_and_can_need_a_wound() {
    let colossus_slayer: CreatureTrait = CreatureTrait::ExtraDamageOncePerTurn {
        name: String::from("Colossus Slayer"),
        dice: dice("1d8"),
        damage_type: None,
        is_target_wounded: true,
        is_ally_next_to_target: false,
    };
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero()
            .multiattack_part(&["Longsword"], 3)
            .creature_trait(colossus_slayer),
        vec![enemy_at(11)],
        &[HIT, 1, HIT, 1, 7, HIT, 1],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    for expected_damage in [4, 4 + 4 + 7, 4 + 4 + 7 + 4] {
        showdown.attack_with(showdown.caster_id, enemy_id);
        assert_eq!(showdown.damage_taken_by(enemy_id), expected_damage);
    }
}

#[test]
fn nobody_has_advantage_against_an_elusive_creature() {
    for (creature_trait, expected_state) in [
        (CreatureTrait::Elusive, AdvantageState::Normal),
        (CreatureTrait::Flyby, AdvantageState::Advantage),
    ] {
        let mut showdown: Showdown = Showdown::start(
            EDITION,
            hero(),
            vec![on_side(
                Showdown::ENEMY_SIDE,
                hero().creature_trait(creature_trait).build(),
                11,
            )],
            &[5, 5],
        );
        showdown.apply_condition(showdown.other_ids[0], Condition::Prone);
        let events: Vec<BattleEvent> =
            showdown.attack_with(showdown.caster_id, showdown.other_ids[0]);
        assert_eq!(
            Showdown::attack_rolls_in(&events)[0].0.advantage_state(),
            expected_state
        );
    }
}

#[test]
fn a_smite_can_spend_a_spell_slot() {
    let smite: SpecialActionBuilder = SpecialActionBuilder::new("Smite")
        .cost(SpecialActionCost::Free)
        .spell_slot(3)
        .effect(Effect::Damage {
            dice: dice("2d8"),
            damage_type: DamageType::Radiant,
        });
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        Showdown::caster_with(Vec::new(), 5).special_action(smite.build()),
        vec![enemy_at(11)],
        &[1, 1, 1, 1],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.use_on(0, &[enemy_id]).unwrap();
    showdown.use_on(0, &[enemy_id]).unwrap();
    assert_eq!(
        showdown.use_on(0, &[enemy_id]),
        Err(RuleViolation::NoSpellSlotLeft {
            combatant_id: showdown.caster_id,
            slot_level: 3,
        })
    );
}

#[test]
fn an_ability_can_dodge_and_dash_without_the_action() {
    let step: SpecialActionBuilder = SpecialActionBuilder::new("Step")
        .cost(SpecialActionCost::BonusAction)
        .on_oneself()
        .effect(Effect::TakeBasicAction {
            basic_action: BasicAction::Dash,
        })
        .effect(Effect::TakeBasicAction {
            basic_action: BasicAction::Dodge,
        });
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero().special_action(step.build()),
        vec![enemy_at(11)],
        &[],
    );
    showdown.use_on_oneself(0).unwrap();
    assert_eq!(
        showdown.battle.active_turns()[0].remaining_movement_in_feet(),
        60
    );
    assert!(showdown.caster().is_dodging());
    assert!(!showdown.battle.active_turns()[0].has_used_action());
}
