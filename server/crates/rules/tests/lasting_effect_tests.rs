mod fixtures;

use fixtures::{Showdown, SpecialActionBuilder, StatBlockBuilder};
use rules::actions::{ActionAim, SpecialActionCost, SpecialActionDefinition};
use rules::attacks::{AttackBonus, AttackFilter, AttackRange, DamageType};
use rules::battlefields::Position;
use rules::combat::{BattleEvent, DungeonMasterCommand, Intent, RuleViolation};
use rules::combatants::{Ability, CombatantID, SavingThrow, StatBlock};
use rules::conditions::{Condition, ConditionDuration, ConditionKind};
use rules::dice::{AdvantageState, D20Roll, DiceExpression};
use rules::effects::{Effect, EffectDuration, EffectEndTrigger, LastingEffect, TurnMoment};
use rules::rulesets::Edition;

const HIT: u32 = 15;
const EDITION: Edition = Edition::Srd52;
const ONE_MINUTE: EffectDuration = EffectDuration::Rounds { count: 10 };

fn dice(text: &str) -> DiceExpression {
    DiceExpression::parse(text).unwrap()
}

fn damage(text: &str, damage_type: DamageType) -> Effect {
    Effect::Damage {
        dice: dice(text),
        damage_type,
    }
}

fn enemy_at(column: u32) -> (u32, StatBlock, Position) {
    (
        Showdown::ENEMY_SIDE,
        Showdown::sturdy("Enemy"),
        Showdown::cell(column, 10),
    )
}

fn free_power(lasting_effect: LastingEffect) -> SpecialActionBuilder {
    SpecialActionBuilder::new("Power")
        .cost(SpecialActionCost::Free)
        .lasting_effect(lasting_effect)
        .duration(ONE_MINUTE)
}

fn hero_with(power: SpecialActionBuilder) -> StatBlockBuilder {
    StatBlockBuilder::new("Hero")
        .hit_points(60)
        .special_action(power.build())
}

fn boosted_hero(lasting_effect: LastingEffect, dice: &[u32]) -> Showdown {
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero_with(free_power(lasting_effect).on_oneself()),
        vec![enemy_at(11)],
        dice,
    );
    showdown.use_on_oneself(0).unwrap();
    showdown
}

fn weakened_enemy(lasting_effect: LastingEffect, dice: &[u32]) -> Showdown {
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero_with(free_power(lasting_effect)),
        vec![enemy_at(11)],
        dice,
    );
    showdown.use_on(0, &[showdown.other_ids[0]]).unwrap();
    showdown
}

fn advantage_of_first_attack(events: &[BattleEvent]) -> AdvantageState {
    let first_attack_roll: D20Roll = Showdown::attack_rolls_in(events)[0].0;
    first_attack_roll.advantage_state()
}

#[test]
fn a_rage_resists_weapons_and_hits_harder_with_strength_only() {
    for (ability, expected_damage) in [(Ability::Strength, 9), (Ability::Dexterity, 7)] {
        let mut showdown: Showdown = Showdown::start(
            EDITION,
            hero_with(SpecialActionBuilder::new("Unused").on_oneself())
                .special_action(rage())
                .attack_bonus(AttackBonus::Calculated {
                    ability,
                    is_proficient: true,
                    extra_bonus: 0,
                }),
            vec![enemy_at(11)],
            &[HIT, 4, HIT, 6],
        );
        let enemy_id: CombatantID = showdown.other_ids[0];
        showdown.use_on_oneself(1).unwrap();

        showdown.attack_with(showdown.caster_id, enemy_id);
        assert_eq!(showdown.damage_taken_by(enemy_id), expected_damage);

        showdown.end_turn_of(showdown.caster_id);
        showdown.attack_with(enemy_id, showdown.caster_id);
        assert_eq!(showdown.damage_taken_by(showdown.caster_id), 4);
    }
}

fn rage() -> SpecialActionDefinition {
    SpecialActionBuilder::new("Rage")
        .cost(SpecialActionCost::BonusAction)
        .on_oneself()
        .lasting_effect(LastingEffect::DamageResistance {
            damage_types: vec![DamageType::Slashing],
        })
        .lasting_effect(LastingEffect::WeaponDamageBonus {
            amount: 2,
            filter: AttackFilter::StrengthMelee,
        })
        .duration(ONE_MINUTE)
        .build()
}

#[test]
fn a_smite_strengthens_only_the_next_hit() {
    let smite: SpecialActionBuilder = free_power(LastingEffect::WeaponHitEffects {
        effects: vec![damage("2d8", DamageType::Radiant)],
        filter: AttackFilter::Melee,
    })
    .on_oneself()
    .end_trigger(EffectEndTrigger::TargetHits);
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero_with(smite).multiattack_part(&["Longsword"], 3),
        vec![enemy_at(11)],
        &[2, HIT, 1, 5, 6, HIT, 1],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.use_on_oneself(0).unwrap();

    showdown.attack_with(showdown.caster_id, enemy_id);
    assert!(showdown.is_under(showdown.caster_id, "Power"));
    showdown.attack_with(showdown.caster_id, enemy_id);
    assert_eq!(showdown.damage_taken_by(enemy_id), 4 + 11);
    assert!(!showdown.is_under(showdown.caster_id, "Power"));
    showdown.attack_with(showdown.caster_id, enemy_id);
    assert_eq!(showdown.damage_taken_by(enemy_id), 4 + 11 + 4);
}

#[test]
fn a_mark_adds_damage_only_to_the_attacks_of_the_one_who_placed_it() {
    let mark: SpecialActionBuilder = free_power(LastingEffect::ExtraDamageFromSource {
        dice: dice("1d6"),
        damage_type: DamageType::Force,
    });
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero_with(mark),
        vec![
            (
                Showdown::CASTER_SIDE,
                Showdown::sturdy("Friend"),
                Showdown::cell(12, 10),
            ),
            enemy_at(11),
        ],
        &[HIT, 1, 6, HIT, 1],
    );
    let friend_id: CombatantID = showdown.other_ids[0];
    let enemy_id: CombatantID = showdown.other_ids[1];
    showdown.use_on(0, &[enemy_id]).unwrap();

    showdown.attack_with(showdown.caster_id, enemy_id);
    assert_eq!(showdown.damage_taken_by(enemy_id), 4 + 6);
    showdown.end_turn_of(showdown.caster_id);
    showdown.attack_with(friend_id, enemy_id);
    assert_eq!(showdown.damage_taken_by(enemy_id), 4 + 6 + 4);
}

#[test]
fn effects_on_attack_rolls_reach_the_right_side() {
    for (lasting_effect, expected_state) in [
        (
            LastingEffect::AttackAdvantage {
                filter: AttackFilter::Any,
            },
            AdvantageState::Advantage,
        ),
        (
            LastingEffect::AttackAdvantage {
                filter: AttackFilter::Ranged,
            },
            AdvantageState::Normal,
        ),
        (
            LastingEffect::AttackDisadvantage,
            AdvantageState::Disadvantage,
        ),
    ] {
        let mut showdown: Showdown = boosted_hero(lasting_effect, &[5, 5, 1]);
        let events: Vec<BattleEvent> =
            showdown.attack_with(showdown.caster_id, showdown.other_ids[0]);
        assert_eq!(advantage_of_first_attack(&events), expected_state);
    }
    for (lasting_effect, expected_state) in [
        (LastingEffect::SourceHasAdvantage, AdvantageState::Advantage),
        (
            LastingEffect::AttackersHaveDisadvantage,
            AdvantageState::Disadvantage,
        ),
    ] {
        let mut showdown: Showdown = weakened_enemy(lasting_effect, &[5, 5, 1]);
        let events: Vec<BattleEvent> =
            showdown.attack_with(showdown.caster_id, showdown.other_ids[0]);
        assert_eq!(advantage_of_first_attack(&events), expected_state);
    }
}

#[test]
fn a_vexed_target_only_grants_advantage_once_and_only_to_its_attacker() {
    let vex: SpecialActionBuilder = free_power(LastingEffect::SourceHasAdvantage)
        .end_trigger(EffectEndTrigger::TargetIsAttackedBySource);
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero_with(vex),
        vec![
            (
                Showdown::CASTER_SIDE,
                Showdown::sturdy("Friend"),
                Showdown::cell(12, 10),
            ),
            enemy_at(11),
        ],
        &[2, 2, 2],
    );
    let friend_id: CombatantID = showdown.other_ids[0];
    let enemy_id: CombatantID = showdown.other_ids[1];
    showdown.use_on(0, &[enemy_id]).unwrap();
    showdown.end_turn_of(showdown.caster_id);

    let friend_events: Vec<BattleEvent> = showdown.attack_with(friend_id, enemy_id);
    assert_eq!(
        advantage_of_first_attack(&friend_events),
        AdvantageState::Normal
    );
    assert!(showdown.is_under(enemy_id, "Power"));

    showdown.end_turn_of(friend_id);
    showdown.end_turn_of(enemy_id);
    let events: Vec<BattleEvent> = showdown.attack_with(showdown.caster_id, enemy_id);
    assert_eq!(
        advantage_of_first_attack(&events),
        AdvantageState::Advantage
    );
    assert!(!showdown.is_under(enemy_id, "Power"));
}

#[test]
fn armor_class_effects_respect_armor_and_minimums() {
    for (lasting_effect, is_armored, expected_armor_class) in [
        (
            LastingEffect::BaseArmorClassWithoutArmor { amount: 13 },
            false,
            15,
        ),
        (
            LastingEffect::BaseArmorClassWithoutArmor { amount: 13 },
            true,
            10,
        ),
        (LastingEffect::MinimumArmorClass { amount: 16 }, true, 16),
        (LastingEffect::MinimumArmorClass { amount: 9 }, false, 10),
    ] {
        let mut hero: StatBlockBuilder =
            hero_with(free_power(lasting_effect).on_oneself()).dexterity(14);
        if is_armored {
            hero = hero.wearing_armor();
        }
        let mut showdown: Showdown = Showdown::start(EDITION, hero, vec![enemy_at(11)], &[]);
        showdown.use_on_oneself(0).unwrap();
        assert_eq!(showdown.caster().armor_class(), expected_armor_class);
    }
}

#[test]
fn speed_effects_change_the_movement_of_the_next_turn() {
    for (lasting_effect, expected_movement_in_feet) in [
        (LastingEffect::SpeedBonus { in_feet: 10 }, 40),
        (LastingEffect::SpeedPenalty { in_feet: 10 }, 20),
        (LastingEffect::SpeedPenalty { in_feet: 50 }, 0),
        (LastingEffect::SpeedDoubled, 60),
        (LastingEffect::SpeedHalved, 15),
    ] {
        let mut showdown: Showdown = boosted_hero(lasting_effect, &[]);
        showdown.end_turns_until_the_caster_acts_again();
        assert_eq!(
            showdown.battle.active_turns()[0].remaining_movement_in_feet(),
            expected_movement_in_feet
        );
    }
}

#[test]
fn a_creature_that_cannot_react_makes_no_opportunity_attack() {
    for (lasting_effect, is_offered) in [
        (LastingEffect::NoReactions, false),
        (LastingEffect::NoHealing, true),
    ] {
        let mut showdown: Showdown = weakened_enemy(lasting_effect, &[]);
        showdown
            .battle
            .submit(Intent::Move {
                combatant_id: showdown.caster_id,
                waypoints: vec![Showdown::cell(5, 10)],
            })
            .unwrap();
        assert_eq!(showdown.battle.interrupted_move().is_some(), is_offered);
    }
}

#[test]
fn a_creature_that_cannot_heal_regains_nothing() {
    let cure: SpecialActionBuilder =
        SpecialActionBuilder::new("Cure").effect(Effect::Heal { dice: dice("1d8") });
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero_with(free_power(LastingEffect::NoHealing)).special_action(cure.build()),
        vec![enemy_at(11)],
        &[7],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.deal_damage(enemy_id, 20);
    showdown.use_on(0, &[enemy_id]).unwrap();

    showdown.use_on(1, &[enemy_id]).unwrap();

    assert_eq!(showdown.damage_taken_by(enemy_id), 20);
}

#[test]
fn an_effect_can_hurt_at_the_start_or_end_of_each_turn() {
    for (moment, damage_after_one_turn_end) in [(TurnMoment::Start, 0), (TurnMoment::End, 4)] {
        let mut showdown: Showdown = boosted_hero(
            LastingEffect::EachTurn {
                moment,
                effects: vec![damage("1d6", DamageType::Acid)],
            },
            &[4, 4, 4],
        );
        showdown.end_turn_of(showdown.caster_id);
        assert_eq!(
            showdown.damage_taken_by(showdown.caster_id),
            damage_after_one_turn_end
        );
        showdown.end_turn_of(showdown.other_ids[0]);
        assert_eq!(showdown.damage_taken_by(showdown.caster_id), 4);
        showdown.assert_replay_matches(EDITION);
    }
}

#[test]
fn dying_from_an_effect_at_the_start_of_a_turn_passes_the_turn_on() {
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero_with(free_power(LastingEffect::EachTurn {
            moment: TurnMoment::Start,
            effects: vec![damage("1d6", DamageType::Acid)],
        })),
        vec![enemy_at(11), enemy_at(20)],
        &[6],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.use_on(0, &[enemy_id]).unwrap();
    showdown.deal_damage(enemy_id, 57);

    showdown.end_turn_of(showdown.caster_id);

    assert!(showdown.combatant(enemy_id).is_down());
    assert_eq!(
        showdown.battle.active_turns()[0].combatant_id(),
        showdown.other_ids[1]
    );
}

#[test]
fn immunities_given_by_an_effect_hold_while_it_lasts() {
    let mut showdown: Showdown = boosted_hero(
        LastingEffect::ConditionImmunity {
            condition: ConditionKind::Frightened,
        },
        &[],
    );
    let result: Result<Vec<BattleEvent>, RuleViolation> = showdown
        .battle
        .submit_dungeon_master_command(DungeonMasterCommand::ApplyCondition {
            combatant_id: showdown.caster_id,
            condition: Condition::Frightened {
                source_id: showdown.other_ids[0],
            },
        });
    assert!(result.is_err());

    let mut immune_to_slashing: Showdown = boosted_hero(
        LastingEffect::DamageImmunity {
            damage_types: vec![DamageType::Slashing],
        },
        &[HIT, 8],
    );
    immune_to_slashing.end_turn_of(immune_to_slashing.caster_id);
    immune_to_slashing.attack_with(
        immune_to_slashing.other_ids[0],
        immune_to_slashing.caster_id,
    );
    assert_eq!(
        immune_to_slashing.damage_taken_by(immune_to_slashing.caster_id),
        0
    );
}

#[test]
fn an_effect_can_end_when_its_target_is_hurt() {
    let sleep: SpecialActionBuilder = free_power(LastingEffect::ImposeCondition {
        condition: ConditionKind::Unconscious,
    })
    .end_trigger(EffectEndTrigger::TargetIsDamaged);
    let mut showdown: Showdown =
        Showdown::start(EDITION, hero_with(sleep), vec![enemy_at(11)], &[]);
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.use_on(0, &[enemy_id]).unwrap();
    assert!(showdown.has_condition(enemy_id, Condition::Unconscious));

    showdown.deal_damage(enemy_id, 1);

    assert!(!showdown.has_condition(enemy_id, Condition::Unconscious));
}

#[test]
fn a_second_use_of_the_same_power_does_not_add_up() {
    let mut showdown: Showdown = boosted_hero(LastingEffect::ArmorClassBonus { amount: 2 }, &[]);
    assert_eq!(showdown.caster().armor_class(), 12);
    showdown
        .use_special_action(showdown.caster_id, 0, ActionAim::Oneself)
        .unwrap();
    assert_eq!(showdown.caster().armor_class(), 12);
}

#[test]
fn a_ranged_filter_only_strengthens_ranged_attacks() {
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero_with(
            free_power(LastingEffect::WeaponDamageBonus {
                amount: 5,
                filter: AttackFilter::Ranged,
            })
            .on_oneself(),
        )
        .attack_range(AttackRange::Ranged {
            normal_range_in_feet: 80,
            long_range_in_feet: 320,
        }),
        vec![enemy_at(15)],
        &[HIT, 1],
    );
    showdown.use_on_oneself(0).unwrap();
    showdown.attack_with(showdown.caster_id, showdown.other_ids[0]);
    assert_eq!(showdown.damage_taken_by(showdown.other_ids[0]), 9);
}

fn saving_throw_total_of(showdown: &mut Showdown) -> i64 {
    let events: Vec<BattleEvent> = showdown
        .use_special_action(showdown.caster_id, 1, ActionAim::Oneself)
        .unwrap();
    for event in events {
        if let BattleEvent::SavingThrowRolled {
            saving_throw_total, ..
        } = event
        {
            return saving_throw_total;
        }
    }
    panic!("no saving throw was rolled");
}

#[test]
fn a_bonus_on_one_kind_of_roll_leaves_the_other_kind_alone() {
    let trial: SpecialActionDefinition = SpecialActionBuilder::new("Trial")
        .on_oneself()
        .cost(SpecialActionCost::Free)
        .effect(Effect::RequireSavingThrow {
            saving_throw: SavingThrow {
                ability: Ability::Wisdom,
                difficulty_class: 5,
            },
            failure_effects: vec![Effect::ApplyCondition {
                condition: ConditionKind::Prone,
                duration: ConditionDuration::UntilRemoved,
            }],
            is_damage_halved_on_success: false,
        })
        .build();
    for (lasting_effect, expected_total) in [
        (LastingEffect::AttackRollBonus { dice: dice("7") }, 10),
        (LastingEffect::SavingThrowBonus { dice: dice("7") }, 17),
    ] {
        let mut showdown: Showdown = Showdown::start(
            EDITION,
            hero_with(free_power(lasting_effect).on_oneself()).special_action(trial.clone()),
            vec![enemy_at(11)],
            &[10],
        );
        showdown
            .use_special_action(showdown.caster_id, 0, ActionAim::Oneself)
            .unwrap();
        assert_eq!(saving_throw_total_of(&mut showdown), expected_total);
    }
}
