mod fixtures;

use fixtures::{Showdown, SpecialActionBuilder, StatBlockBuilder};
use rules::actions::{ActionAim, ActionTargeting, SpecialActionCost};
use rules::attacks::{AttackBonus, AttackCost, AttackOutcome, AttackRange, DamageType};
use rules::battlefields::{AreaShape, Position};
use rules::combat::{BattleEvent, Intent, RuleViolation};
use rules::combatants::{Ability, CombatantID, LifeState, SavingThrow, StatBlock};
use rules::conditions::{Condition, ConditionDuration, ConditionKind};
use rules::dice::DiceExpression;
use rules::effects::{Effect, EffectDuration, LastingEffect};
use rules::rulesets::Edition;

const HIT: u32 = 15;
const EDITION: Edition = Edition::Srd52;

fn dice(text: &str) -> DiceExpression {
    DiceExpression::parse(text).unwrap()
}

fn fire(text: &str) -> Effect {
    Effect::Damage {
        dice: dice(text),
        damage_type: DamageType::Fire,
    }
}

fn enemy_at(column: u32, row: u32) -> (u32, StatBlock, Position) {
    (
        Showdown::ENEMY_SIDE,
        Showdown::sturdy("Enemy"),
        Showdown::cell(column, row),
    )
}

fn hero() -> StatBlockBuilder {
    StatBlockBuilder::new("Hero").hit_points(40)
}

#[test]
fn a_limited_action_stops_working_when_its_uses_run_out() {
    let second_wind: SpecialActionBuilder = SpecialActionBuilder::new("Second Wind")
        .cost(SpecialActionCost::BonusAction)
        .on_oneself()
        .spends("Second Wind", 1)
        .effect(Effect::Heal {
            dice: dice("1d10+1"),
        });
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero()
            .resource("Second Wind", 1)
            .special_action(second_wind.build()),
        vec![enemy_at(11, 10)],
        &[6],
    );
    showdown.deal_damage(showdown.caster_id, 20);

    showdown.use_on_oneself(0).unwrap();

    assert_eq!(showdown.damage_taken_by(showdown.caster_id), 13);
    assert_eq!(showdown.caster().resource_count("Second Wind"), 0);
    assert!(!showdown.battle.active_turns()[0].has_used_action());
    showdown.end_turns_until_the_caster_acts_again();
    assert_eq!(
        showdown.use_on_oneself(0),
        Err(RuleViolation::NotEnoughOfResource {
            combatant_id: showdown.caster_id,
            resource: String::from("Second Wind"),
            needed_count: 1,
            remaining_count: 0,
        })
    );
    showdown.assert_replay_matches(EDITION);
}

#[test]
fn a_bonus_action_ability_needs_the_bonus_action() {
    let stomp: SpecialActionBuilder = SpecialActionBuilder::new("Stomp")
        .cost(SpecialActionCost::BonusAction)
        .effect(fire("1d4"));
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero().special_action(stomp.build()),
        vec![enemy_at(11, 10)],
        &[2],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];

    showdown.use_on(0, &[enemy_id]).unwrap();

    assert_eq!(
        showdown.use_on(0, &[enemy_id]),
        Err(RuleViolation::BonusActionAlreadyUsed {
            combatant_id: showdown.caster_id
        })
    );
}

#[test]
fn a_surge_of_action_gives_the_action_back() {
    let action_surge: SpecialActionBuilder = SpecialActionBuilder::new("Action Surge")
        .cost(SpecialActionCost::Free)
        .on_oneself()
        .spends("Action Surge", 1)
        .effect(Effect::GrantAction);
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero()
            .resource("Action Surge", 1)
            .special_action(action_surge.build()),
        vec![enemy_at(11, 10)],
        &[HIT, 4, HIT, 5],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];

    showdown.attack_with(showdown.caster_id, enemy_id);
    showdown.use_on_oneself(0).unwrap();
    showdown.attack_with(showdown.caster_id, enemy_id);

    assert_eq!(showdown.damage_taken_by(enemy_id), 7 + 8);
}

#[test]
fn a_breath_weapon_rolls_its_damage_once_and_only_hits_its_area() {
    let breath: SpecialActionBuilder = SpecialActionBuilder::new("Breath")
        .targeting(ActionTargeting::Area {
            shape: AreaShape::Cone { length_in_feet: 15 },
            is_sparing_allies: false,
        })
        .effect(Effect::RequireSavingThrow {
            saving_throw: SavingThrow {
                ability: Ability::Dexterity,
                difficulty_class: 12,
            },
            failure_effects: vec![fire("2d6")],
            is_damage_halved_on_success: true,
        });
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero().special_action(breath.build()),
        vec![enemy_at(11, 10), enemy_at(12, 10), enemy_at(10, 12)],
        &[5, 4, 2, 18],
    );

    let events: Vec<BattleEvent> = showdown
        .use_special_action(
            showdown.caster_id,
            0,
            ActionAim::Direction {
                toward: Showdown::cell(12, 10),
            },
        )
        .unwrap();

    assert_eq!(
        Showdown::damage_amounts_in(&events),
        vec![(showdown.other_ids[0], 9), (showdown.other_ids[1], 4)]
    );
    assert!(matches!(
        showdown.use_on(0, &[showdown.other_ids[0]]),
        Err(RuleViolation::ActionAlreadyUsed { .. })
    ));
}

#[test]
fn an_emanation_catches_everyone_near_its_user_but_not_the_user() {
    let burst: SpecialActionBuilder = SpecialActionBuilder::new("Burst")
        .targeting(ActionTargeting::Area {
            shape: AreaShape::Emanation { radius_in_feet: 10 },
            is_sparing_allies: false,
        })
        .effect(fire("1d6"));
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero().special_action(burst.build()),
        vec![enemy_at(12, 10), enemy_at(13, 10), enemy_at(9, 9)],
        &[3],
    );

    let events: Vec<BattleEvent> = showdown.use_on_oneself(0).unwrap();

    assert_eq!(
        Showdown::damage_amounts_in(&events),
        vec![(showdown.other_ids[0], 3), (showdown.other_ids[2], 3)]
    );
}

#[test]
fn a_legendary_action_happens_outside_its_users_turn_and_comes_back_each_turn() {
    let tail: SpecialActionBuilder = SpecialActionBuilder::new("Tail Swipe")
        .cost(SpecialActionCost::Legendary)
        .spends("Legendary Actions", 1)
        .effect(Effect::MakeAttack {
            attack_name: String::from("Longsword"),
        });
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero()
            .resource_each_turn("Legendary Actions", 1)
            .special_action(tail.build()),
        vec![enemy_at(11, 10)],
        &[HIT, 2],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];

    assert_eq!(
        showdown.use_on(0, &[enemy_id]),
        Err(RuleViolation::OnlyOutsideOwnTurn {
            combatant_id: showdown.caster_id
        })
    );
    showdown.end_turn_of(showdown.caster_id);
    showdown.use_on(0, &[enemy_id]).unwrap();
    assert_eq!(showdown.damage_taken_by(enemy_id), 5);
    assert_eq!(showdown.caster().resource_count("Legendary Actions"), 0);

    showdown.end_turn_of(enemy_id);
    assert_eq!(showdown.caster().resource_count("Legendary Actions"), 1);
}

#[test]
fn healing_from_a_pool_takes_only_what_is_missing() {
    let lay_on_hands: SpecialActionBuilder =
        SpecialActionBuilder::new("Lay on Hands").effect(Effect::HealFromResource {
            resource: String::from("Lay on Hands"),
        });
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero()
            .resource("Lay on Hands", 25)
            .special_action(lay_on_hands.build()),
        vec![
            (
                Showdown::CASTER_SIDE,
                Showdown::sturdy("Friend"),
                Showdown::cell(11, 10),
            ),
            enemy_at(20, 10),
        ],
        &[],
    );
    let friend_id: CombatantID = showdown.other_ids[0];
    showdown.deal_damage(friend_id, 10);

    showdown.use_on(0, &[friend_id]).unwrap();
    assert_eq!(showdown.damage_taken_by(friend_id), 0);
    assert_eq!(showdown.caster().resource_count("Lay on Hands"), 15);

    showdown.deal_damage(friend_id, 40);
    showdown.end_turns_until_the_caster_acts_again();
    showdown.use_on(0, &[friend_id]).unwrap();
    assert_eq!(showdown.damage_taken_by(friend_id), 25);
    assert_eq!(showdown.caster().resource_count("Lay on Hands"), 0);
}

#[test]
fn a_push_stops_at_the_first_taken_space() {
    for (blocker_column, expected_column) in [(20, 14), (13, 12)] {
        let mut showdown: Showdown = Showdown::start(
            EDITION,
            hero().special_action(
                SpecialActionBuilder::new("Gust")
                    .effect(Effect::Push {
                        distance_in_feet: 15,
                    })
                    .build(),
            ),
            vec![enemy_at(11, 10), enemy_at(blocker_column, 10)],
            &[],
        );
        let enemy_id: CombatantID = showdown.other_ids[0];

        showdown.use_on(0, &[enemy_id]).unwrap();

        assert_eq!(
            showdown.combatant(enemy_id).position(),
            Showdown::cell(expected_column, 10)
        );
        showdown.assert_replay_matches(EDITION);
    }
}

#[test]
fn ending_a_condition_also_ends_the_effect_that_caused_it() {
    let scare: SpecialActionBuilder = SpecialActionBuilder::new("Scare")
        .lasting_effect(LastingEffect::ImposeCondition {
            condition: ConditionKind::Poisoned,
        })
        .duration(EffectDuration::Rounds { count: 10 });
    let cure: SpecialActionBuilder = SpecialActionBuilder::new("Cure")
        .cost(SpecialActionCost::BonusAction)
        .effect(Effect::EndCondition {
            condition: ConditionKind::Poisoned,
        });
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero()
            .special_action(scare.build())
            .special_action(cure.build()),
        vec![enemy_at(11, 10)],
        &[],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];

    showdown.use_on(0, &[enemy_id]).unwrap();
    assert!(showdown.has_condition(enemy_id, Condition::Poisoned));
    assert!(showdown.is_under(enemy_id, "Scare"));

    showdown.use_on(1, &[enemy_id]).unwrap();
    assert!(!showdown.has_condition(enemy_id, Condition::Poisoned));
    assert!(!showdown.is_under(enemy_id, "Scare"));
}

#[test]
fn a_bonus_attack_needs_an_attack_first_and_uses_the_bonus_action() {
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero()
            .additional_attack("Offhand", AttackRange::Melee { reach_in_feet: 5 })
            .attack_cost("Offhand", AttackCost::BonusActionAfterAttack),
        vec![enemy_at(11, 10)],
        &[HIT, 4, HIT, 3],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    let offhand: Intent = Intent::Attack {
        attacker_id: showdown.caster_id,
        target_id: enemy_id,
        attack_index: 1,
    };

    assert_eq!(
        showdown.battle.submit(offhand.clone()),
        Err(RuleViolation::HasNotAttackedYet {
            combatant_id: showdown.caster_id
        })
    );
    showdown.attack_with(showdown.caster_id, enemy_id);
    showdown.battle.submit(offhand.clone()).unwrap();

    assert_eq!(showdown.damage_taken_by(enemy_id), 7 + 3);
    assert!(showdown.battle.active_turns()[0].has_used_bonus_action());
    assert_eq!(
        showdown.battle.submit(offhand),
        Err(RuleViolation::BonusActionAlreadyUsed {
            combatant_id: showdown.caster_id
        })
    );
}

#[test]
fn a_flurry_grants_more_attacks_without_the_action() {
    let flurry: SpecialActionBuilder = SpecialActionBuilder::new("Flurry")
        .cost(SpecialActionCost::BonusAction)
        .on_oneself()
        .effect(Effect::GrantAttacks {
            attack_name: String::from("Longsword"),
            count: 2,
        });
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero().special_action(flurry.build()),
        vec![enemy_at(11, 10)],
        &[HIT, 1, HIT, 1, HIT, 1],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];

    showdown.use_on_oneself(0).unwrap();
    showdown.attack_with(showdown.caster_id, enemy_id);
    showdown.attack_with(showdown.caster_id, enemy_id);
    assert!(!showdown.battle.active_turns()[0].has_used_action());

    showdown.attack_with(showdown.caster_id, enemy_id);
    assert!(showdown.battle.active_turns()[0].has_used_action());
    assert_eq!(showdown.damage_taken_by(enemy_id), 4 * 3);
}

#[test]
fn a_graze_hurts_on_a_miss() {
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero()
            .attack_bonus(AttackBonus::Set { value: 0 })
            .miss_effects(vec![Effect::Damage {
                dice: dice("3"),
                damage_type: DamageType::Slashing,
            }]),
        vec![enemy_at(11, 10)],
        &[2],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];

    let events: Vec<BattleEvent> = showdown.attack_with(showdown.caster_id, enemy_id);

    assert_eq!(Showdown::attack_rolls_in(&events)[0].2, AttackOutcome::Miss);
    assert_eq!(showdown.damage_taken_by(enemy_id), 3);
}

#[test]
fn temporary_hit_points_go_first_and_do_not_add_up() {
    let heroism: SpecialActionBuilder = SpecialActionBuilder::new("Rally")
        .cost(SpecialActionCost::Free)
        .on_oneself()
        .effect(Effect::GrantTemporaryHitPoints { dice: dice("1d8") });
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero().special_action(heroism.build()),
        vec![enemy_at(11, 10)],
        &[6, 3],
    );

    showdown.use_on_oneself(0).unwrap();
    showdown.use_on_oneself(0).unwrap();
    assert_eq!(showdown.caster().hit_points().temporary(), 6);

    showdown.deal_damage(showdown.caster_id, 4);
    assert_eq!(showdown.caster().hit_points().temporary(), 2);
    assert_eq!(showdown.damage_taken_by(showdown.caster_id), 0);

    showdown.deal_damage(showdown.caster_id, 41);
    assert_eq!(showdown.caster().life_state(), LifeState::Alive);
    assert_eq!(showdown.damage_taken_by(showdown.caster_id), 39);
    showdown.assert_replay_matches(EDITION);
}

#[test]
fn more_maximum_hit_points_also_raise_the_current_ones() {
    let aid: SpecialActionBuilder = SpecialActionBuilder::new("Aid")
        .on_oneself()
        .effect(Effect::IncreaseMaximumHitPoints { amount: 5 });
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero().special_action(aid.build()),
        vec![enemy_at(11, 10)],
        &[],
    );
    showdown.deal_damage(showdown.caster_id, 10);

    showdown.use_on_oneself(0).unwrap();

    assert_eq!(showdown.caster().hit_points().maximum(), 45);
    assert_eq!(showdown.caster().hit_points().current(), 35);
}

#[test]
fn a_battle_survives_being_written_and_read_back() {
    let trip: SpecialActionBuilder =
        SpecialActionBuilder::new("Trip").effect(Effect::ApplyCondition {
            condition: ConditionKind::Prone,
            duration: ConditionDuration::UntilRemoved,
        });
    let mut showdown: Showdown = Showdown::start(
        EDITION,
        hero().special_action(trip.build()),
        vec![enemy_at(11, 10)],
        &[HIT, 4],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.use_on(0, &[enemy_id]).unwrap();
    showdown.end_turn_of(showdown.caster_id);

    let text: String = serde_json::to_string(showdown.battle.event_log()).unwrap();
    let event_log: Vec<BattleEvent> = serde_json::from_str(&text).unwrap();

    assert_eq!(event_log, showdown.battle.event_log());
}
