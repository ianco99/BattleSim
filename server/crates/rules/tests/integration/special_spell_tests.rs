use crate::fixtures::{Showdown, SpellBuilder};
use rules::actions::{ActionAim, ActionCost, BasicAction};
use rules::battlefields::Position;
use rules::combat::{BattleEvent, DungeonMasterCommand, Intent, Maneuver, RuleViolation};
use rules::combatants::{CombatantID, CreatureType, LifeState, StatBlock};
use rules::conditions::{Condition, ConditionKind};
use rules::dice::AdvantageState;
use rules::effects::{Effect, EffectRequirement, LastingEffect};
use rules::rulesets::Edition;
use rules::spells::Spell;

fn enemy_with(hit_points: u32, column: u32) -> (u32, StatBlock, Position) {
    let mut stat_block: StatBlock = Showdown::sturdy("Enemy");
    stat_block.maximum_hit_points = hit_points;
    (Showdown::ENEMY_SIDE, stat_block, Showdown::cell(column, 10))
}

fn against(spells: Vec<Spell>, enemies: Vec<(u32, StatBlock, Position)>, dice: &[u32]) -> Showdown {
    Showdown::start(
        Edition::Srd52,
        Showdown::caster_with(spells, 1),
        enemies,
        dice,
    )
}

fn step_to(column: u32) -> ActionAim {
    ActionAim::Space {
        position: Showdown::cell(column, 10),
    }
}

#[test]
fn teleporting_needs_a_free_space_within_range() {
    let mut showdown: Showdown = against(
        vec![SpellBuilder::shimmering_step().build()],
        vec![enemy_with(60, 11)],
        &[],
    );
    assert!(matches!(
        showdown.cast(0, 1, step_to(11)).unwrap_err(),
        RuleViolation::SpaceIsOccupied { .. }
    ));
    assert!(matches!(
        showdown.cast(0, 1, step_to(17)).unwrap_err(),
        RuleViolation::PointBeyondRange {
            distance_in_feet: 35,
            range_in_feet: 30,
            ..
        }
    ));

    showdown.cast(0, 1, step_to(16)).unwrap();

    assert_eq!(showdown.caster().position(), Showdown::cell(16, 10));
    assert!(showdown.battle.interrupted_move().is_none());
    assert_eq!(
        showdown.battle.active_turns()[0].remaining_movement_in_feet(),
        30
    );
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn teleporting_escapes_a_grapple() {
    let mut showdown: Showdown = against(
        vec![SpellBuilder::shimmering_step().build()],
        vec![enemy_with(60, 11)],
        &[1],
    );
    let caster_id: CombatantID = showdown.caster_id;
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.end_turn_of(caster_id);
    showdown
        .battle
        .submit(Intent::PerformManeuver {
            combatant_id: enemy_id,
            target_id: caster_id,
            maneuver: Maneuver::Grapple,
        })
        .unwrap();
    assert!(
        showdown
            .caster()
            .conditions()
            .has_kind(ConditionKind::Grappled)
    );
    showdown.end_turn_of(enemy_id);

    showdown.cast(0, 1, step_to(4)).unwrap();

    assert!(
        !showdown
            .caster()
            .conditions()
            .has_kind(ConditionKind::Grappled)
    );
}

#[test]
fn a_deadly_word_only_kills_the_weak() {
    let word: Spell = SpellBuilder::automatic(
        "Deadly Word",
        vec![Effect::OnlyIf {
            requirement: EffectRequirement::TargetHasAtMost { hit_points: 50 },
            effects: vec![Effect::Die],
        }],
    )
    .build();
    let mut showdown: Showdown = against(
        vec![word.clone()],
        vec![enemy_with(51, 11), enemy_with(50, 12)],
        &[],
    );
    let sturdy_id: CombatantID = showdown.other_ids[0];
    let weak_id: CombatantID = showdown.other_ids[1];
    showdown.cast_on(0, 1, &[sturdy_id]).unwrap();
    showdown.end_turns_until_the_caster_acts_again();
    showdown.cast_on(0, 1, &[weak_id]).unwrap();

    assert_eq!(showdown.combatant(sturdy_id).life_state(), LifeState::Alive);
    assert_eq!(showdown.damage_taken_by(sturdy_id), 0);
    assert_eq!(showdown.combatant(weak_id).life_state(), LifeState::Dead);
    assert_eq!(showdown.combatant(weak_id).hit_points().current(), 0);
}

#[test]
fn a_death_ward_works_once_against_damage_and_against_death() {
    let ward: Spell = SpellBuilder::boon("Ward", LastingEffect::DeathWard).build();
    let word: Spell = SpellBuilder::automatic("Deadly Word", vec![Effect::Die]).build();
    let mut showdown: Showdown = against(vec![ward, word], vec![enemy_with(60, 11)], &[]);
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.cast_on(0, 1, &[enemy_id]).unwrap();

    showdown.deal_damage(enemy_id, 500);
    assert_eq!(showdown.combatant(enemy_id).hit_points().current(), 1);
    assert!(!showdown.is_under(enemy_id, "ward"));

    showdown.end_turns_until_the_caster_acts_again();
    showdown.cast_on(0, 1, &[enemy_id]).unwrap();
    showdown.end_turns_until_the_caster_acts_again();
    showdown.cast_on(1, 1, &[enemy_id]).unwrap();
    assert_eq!(showdown.combatant(enemy_id).life_state(), LifeState::Alive);

    showdown.deal_damage(enemy_id, 1);
    assert!(showdown.combatant(enemy_id).is_down());
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn a_hit_point_pool_takes_the_weakest_first() {
    let mut undead: (u32, StatBlock, Position) = enemy_with(1, 14);
    undead.1.creature_type = CreatureType::Undead;
    let mut showdown: Showdown = against(
        vec![SpellBuilder::slumber().build()],
        vec![
            enemy_with(12, 16),
            enemy_with(9, 17),
            undead,
            enemy_with(10, 18),
        ],
        &[4, 4, 4, 4, 4],
    );
    let aim: ActionAim = ActionAim::Point {
        center: Showdown::cell(17, 10),
    };

    let events: Vec<BattleEvent> = showdown.cast(0, 1, aim).unwrap();

    let mut asleep: Vec<bool> = Vec::new();
    for enemy_id in &showdown.other_ids {
        asleep.push(
            showdown
                .combatant(*enemy_id)
                .conditions()
                .has_kind(ConditionKind::Unconscious),
        );
    }
    assert_eq!(asleep, vec![false, true, false, true]);
    assert!(events.iter().any(|event: &BattleEvent| matches!(
        event,
        BattleEvent::HitPointPoolRolled { affected_ids, .. } if affected_ids.len() == 2
    )));
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn a_higher_slot_enlarges_the_hit_point_pool() {
    let mut showdown: Showdown = against(
        vec![SpellBuilder::slumber().build()],
        vec![enemy_with(28, 16)],
        &[4, 4, 4, 4, 4, 4, 4],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];

    showdown
        .cast(
            0,
            2,
            ActionAim::Point {
                center: Showdown::cell(17, 10),
            },
        )
        .unwrap();

    assert!(
        showdown
            .combatant(enemy_id)
            .conditions()
            .has_kind(ConditionKind::Unconscious)
    );
}

#[test]
fn drowsiness_turns_into_sleep_on_a_second_failure() {
    let mut showdown: Showdown = against(
        vec![SpellBuilder::drowsiness().build()],
        vec![enemy_with(60, 11)],
        &[1, 1],
    );
    let caster_id: CombatantID = showdown.caster_id;
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.cast_on(0, 1, &[enemy_id]).unwrap();
    assert!(
        !showdown
            .combatant(enemy_id)
            .conditions()
            .has_kind(ConditionKind::Unconscious)
    );
    showdown.end_turn_of(caster_id);
    showdown.end_turn_of(enemy_id);

    assert!(
        showdown
            .combatant(enemy_id)
            .conditions()
            .has_kind(ConditionKind::Unconscious)
    );
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn a_word_of_stunning_allows_only_later_saving_throws() {
    let mut showdown: Showdown = against(
        vec![SpellBuilder::word_of_stunning().build()],
        vec![enemy_with(50, 11), enemy_with(51, 12)],
        &[20],
    );
    let caster_id: CombatantID = showdown.caster_id;
    let weak_id: CombatantID = showdown.other_ids[0];
    let sturdy_id: CombatantID = showdown.other_ids[1];
    showdown.cast_on(0, 1, &[weak_id]).unwrap();
    assert!(
        showdown
            .combatant(weak_id)
            .conditions()
            .has(Condition::Stunned)
    );
    showdown.end_turn_of(caster_id);
    showdown.end_turn_of(weak_id);
    assert!(
        !showdown
            .combatant(weak_id)
            .conditions()
            .has(Condition::Stunned)
    );
    showdown.end_turn_of(sturdy_id);

    showdown.cast_on(0, 1, &[sturdy_id]).unwrap();
    assert!(
        !showdown
            .combatant(sturdy_id)
            .conditions()
            .has(Condition::Stunned)
    );
}

#[test]
fn a_restoration_ends_only_the_first_condition_on_its_list() {
    let restoration: Spell = SpellBuilder::automatic(
        "Restoration",
        vec![Effect::EndFirstCondition {
            conditions: vec![
                ConditionKind::Paralyzed,
                ConditionKind::Blinded,
                ConditionKind::Poisoned,
            ],
        }],
    )
    .build();
    let mut showdown: Showdown = against(vec![restoration], vec![enemy_with(60, 11)], &[]);
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.apply_condition(enemy_id, Condition::Poisoned);
    showdown.apply_condition(enemy_id, Condition::Blinded);

    showdown.cast_on(0, 1, &[enemy_id]).unwrap();

    let enemy_conditions = showdown.combatant(enemy_id).conditions();
    assert!(!enemy_conditions.has(Condition::Blinded));
    assert!(enemy_conditions.has(Condition::Poisoned));
}

#[test]
fn protection_only_hinders_attackers_of_the_listed_types() {
    let protection: Spell = SpellBuilder::boon(
        "Protection",
        LastingEffect::AttackersOfTypesHaveDisadvantage {
            creature_types: vec![CreatureType::Undead],
        },
    )
    .build();
    for (creature_type, expected_state) in [
        (CreatureType::Undead, AdvantageState::Disadvantage),
        (CreatureType::Beast, AdvantageState::Normal),
    ] {
        let mut attacker: (u32, StatBlock, Position) = enemy_with(60, 11);
        attacker.1.creature_type = creature_type;
        let mut showdown: Showdown = against(vec![protection.clone()], vec![attacker], &[2, 3]);
        let caster_id: CombatantID = showdown.caster_id;
        let enemy_id: CombatantID = showdown.other_ids[0];
        showdown.cast_on(0, 1, &[caster_id]).unwrap();
        showdown.end_turn_of(caster_id);

        let events: Vec<BattleEvent> = showdown.attack_with(enemy_id, caster_id);

        assert_eq!(
            Showdown::attack_rolls_in(&events)[0].0.advantage_state(),
            expected_state
        );
    }
}

#[test]
fn a_spell_can_allow_dashing_as_a_bonus_action() {
    let retreat: Spell = SpellBuilder::boon(
        "Retreat",
        LastingEffect::BonusActionOption {
            basic_action: BasicAction::Dash,
        },
    )
    .build();
    let mut showdown: Showdown = against(vec![retreat], vec![enemy_with(60, 11)], &[]);
    let caster_id: CombatantID = showdown.caster_id;
    let dash: Intent = Intent::Dash {
        combatant_id: caster_id,
        action_cost: ActionCost::BonusAction,
    };
    assert!(showdown.battle.submit(dash.clone()).is_err());

    showdown.cast_on(0, 1, &[caster_id]).unwrap();
    showdown.battle.submit(dash).unwrap();

    assert_eq!(
        showdown.battle.active_turns()[0].remaining_movement_in_feet(),
        60
    );
}

#[test]
fn a_medicine_check_stabilizes_the_dying() {
    let mut friend: (u32, StatBlock, Position) = enemy_with(20, 11);
    friend.0 = Showdown::CASTER_SIDE;
    friend.1.can_make_death_saving_throws = true;
    let mut showdown: Showdown = against(Vec::new(), vec![friend, enemy_with(60, 12)], &[2, 7]);
    let caster_id: CombatantID = showdown.caster_id;
    let friend_id: CombatantID = showdown.other_ids[0];
    let enemy_id: CombatantID = showdown.other_ids[1];
    let stabilize: Intent = Intent::Stabilize {
        combatant_id: caster_id,
        target_id: friend_id,
    };
    assert_eq!(
        showdown.battle.submit(stabilize.clone()).unwrap_err(),
        RuleViolation::TargetIsNotDying {
            target_id: friend_id
        }
    );
    showdown.deal_damage(friend_id, 20);
    showdown.battle.submit(stabilize.clone()).unwrap();
    assert!(matches!(
        showdown.combatant(friend_id).life_state(),
        LifeState::Dying { .. }
    ));
    assert_eq!(
        showdown.battle.submit(stabilize.clone()).unwrap_err(),
        RuleViolation::ActionAlreadyUsed {
            combatant_id: caster_id
        }
    );
    showdown.command(DungeonMasterCommand::ActFreely { intent: stabilize });

    assert_eq!(
        showdown.combatant(friend_id).life_state(),
        LifeState::Stable
    );
    assert_eq!(showdown.combatant(enemy_id).life_state(), LifeState::Alive);
}
