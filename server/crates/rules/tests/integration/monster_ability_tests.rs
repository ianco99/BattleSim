use crate::fixtures::{Showdown, SpecialActionBuilder, SpellBuilder, StatBlockBuilder};
use rules::actions::{ActionAim, ActionOption, ActionTargeting, ResourceCost, SpecialActionCost};
use rules::attacks::{AttackRange, DamageAffinities, DamageType};
use rules::battlefields::{AreaShape, Position};
use rules::combat::{BattleEvent, DungeonMasterCommand, Intent, RuleViolation};
use rules::combatants::{
    Ability, CombatantID, CreatureTrait, LifeState, MovementKind, SavingThrow, SpecialSpeed,
    StatBlock,
};
use rules::conditions::{Condition, ConditionDuration, ConditionKind};
use rules::dice::DiceExpression;
use rules::effects::{
    Effect, EffectDuration, EffectEndTrigger, EffectRequirement, EffectSource, LastingEffect,
    LastingEffectGroup, TurnMoment,
};
use rules::rulesets::Edition;
use rules::spells::{InnateCasting, Spell, SpellSlots, Spellcasting};

const LEGENDARY_RESISTANCE: &str = "Legendary Resistance";

fn damage(dice: &str, damage_type: DamageType) -> Effect {
    Effect::Damage {
        dice: DiceExpression::parse(dice).unwrap(),
        damage_type,
    }
}

fn save_or(difficulty_class: u32, failure_effects: Vec<Effect>) -> Effect {
    Effect::RequireSavingThrow {
        saving_throw: SavingThrow {
            ability: Ability::Constitution,
            difficulty_class,
        },
        failure_effects,
        is_damage_halved_on_success: false,
    }
}

fn against(
    monster: StatBlockBuilder,
    enemy: StatBlock,
    position: Position,
    dice: &[u32],
) -> Showdown {
    Showdown::start(
        Edition::Srd51,
        monster,
        vec![(Showdown::ENEMY_SIDE, enemy, position)],
        dice,
    )
}

fn walk(showdown: &mut Showdown, waypoints: Vec<Position>) {
    showdown
        .battle
        .submit(Intent::Move {
            combatant_id: showdown.caster_id,
            waypoints,
        })
        .unwrap();
}

fn charger() -> StatBlockBuilder {
    StatBlockBuilder::new("Charger").speed(60).hit_effects(vec![
        damage("1d4", DamageType::Piercing),
        Effect::OnlyIf {
            requirement: EffectRequirement::AttackerMovedStraight {
                distance_in_feet: 20,
            },
            effects: vec![damage("1d6", DamageType::Piercing)],
        },
    ])
}

#[test]
fn a_charge_needs_a_straight_run_at_the_target() {
    let enemy_position: Position = Showdown::cell(17, 10);
    for (waypoints, expected_damage) in [
        (vec![Showdown::cell(16, 10)], 7),
        (vec![Showdown::cell(8, 10), Showdown::cell(16, 10)], 7),
        (
            vec![
                Showdown::cell(13, 10),
                Showdown::cell(13, 14),
                Showdown::cell(16, 11),
            ],
            3,
        ),
        (vec![Showdown::cell(18, 10)], 3),
    ] {
        let mut showdown: Showdown = against(
            charger(),
            Showdown::sturdy("Enemy"),
            enemy_position,
            &[15, 3, 4],
        );
        if waypoints[0] == Showdown::cell(18, 10) {
            walk(
                &mut showdown,
                vec![Showdown::cell(13, 11), Showdown::cell(17, 11)],
            );
        } else {
            walk(&mut showdown, waypoints.clone());
        }
        showdown.attack_with(showdown.caster_id, showdown.other_ids[0]);
        assert_eq!(
            showdown.damage_taken_by(showdown.other_ids[0]),
            expected_damage,
            "{waypoints:?}"
        );
    }
}

#[test]
fn a_draining_attack_lowers_the_maximum_and_heals_the_attacker() {
    let vampire: StatBlockBuilder =
        StatBlockBuilder::new("Vampire")
            .hit_points(40)
            .hit_effects(vec![
                damage("1d6", DamageType::Piercing),
                damage("1d8", DamageType::Necrotic),
                Effect::ReduceMaximumHitPointsByDamage {
                    damage_type: Some(DamageType::Necrotic),
                },
                Effect::HealSourceByDamage {
                    damage_type: Some(DamageType::Necrotic),
                    is_halved: false,
                },
            ]);
    let mut showdown: Showdown = against(
        vampire,
        Showdown::sturdy("Enemy"),
        Showdown::cell(11, 10),
        &[15, 3, 7],
    );
    showdown.deal_damage(showdown.caster_id, 10);
    showdown.attack_with(showdown.caster_id, showdown.other_ids[0]);

    let enemy_id: CombatantID = showdown.other_ids[0];
    assert_eq!(showdown.combatant(enemy_id).hit_points().maximum(), 53);
    assert_eq!(showdown.combatant(enemy_id).hit_points().current(), 50);
    assert_eq!(showdown.damage_taken_by(showdown.caster_id), 3);
    showdown.assert_replay_matches(Edition::Srd51);
}

#[test]
fn a_drain_behind_a_saving_throw_uses_the_damage_of_the_hit() {
    let wraith: StatBlockBuilder = StatBlockBuilder::new("Wraith").hit_effects(vec![
        damage("1d8", DamageType::Necrotic),
        save_or(
            14,
            vec![Effect::ReduceMaximumHitPointsByDamage { damage_type: None }],
        ),
    ]);
    for (saving_throw_roll, expected_maximum) in [(5, 54), (18, 60)] {
        let mut showdown: Showdown = against(
            wraith.clone(),
            Showdown::sturdy("Enemy"),
            Showdown::cell(11, 10),
            &[15, 6, saving_throw_roll],
        );
        showdown.attack_with(showdown.caster_id, showdown.other_ids[0]);
        assert_eq!(
            showdown
                .combatant(showdown.other_ids[0])
                .hit_points()
                .maximum(),
            expected_maximum
        );
    }
}

#[test]
fn nonmagical_attacks_are_resisted_unless_the_weapons_are_magic() {
    let ghost: StatBlock = StatBlockBuilder::new("Ghost")
        .hit_points(60)
        .damage_affinities(DamageAffinities {
            resistances_to_nonmagical_attacks: vec![DamageType::Slashing],
            ..DamageAffinities::default()
        })
        .build();
    let fighter: StatBlockBuilder =
        StatBlockBuilder::new("Fighter").hit_effects(vec![damage("1d8", DamageType::Slashing)]);
    for (attacker, expected_damage) in [
        (fighter.clone(), 4),
        (fighter.creature_trait(CreatureTrait::MagicWeapons), 8),
    ] {
        let mut showdown: Showdown =
            against(attacker, ghost.clone(), Showdown::cell(11, 10), &[15, 8]);
        showdown.attack_with(showdown.caster_id, showdown.other_ids[0]);
        assert_eq!(
            showdown.damage_taken_by(showdown.other_ids[0]),
            expected_damage
        );
    }
}

fn against_a_duelist(attacker: StatBlockBuilder, distance_in_cells: u32, dice: &[u32]) -> Showdown {
    let duelist: StatBlock = StatBlockBuilder::new("Duelist")
        .hit_points(60)
        .armor_class(14)
        .creature_trait(CreatureTrait::Parry {
            armor_class_bonus: 3,
        })
        .build();
    against(
        attacker,
        duelist,
        Showdown::cell(10 + distance_in_cells, 10),
        dice,
    )
}

#[test]
fn a_parry_is_offered_on_every_melee_hit_and_can_be_declined() {
    for (attack_roll, is_parrying, expected_damage) in
        [(16, true, 0), (16, false, 8), (18, true, 8), (20, true, 13)]
    {
        let mut showdown: Showdown =
            against_a_duelist(StatBlockBuilder::new("Attacker"), 1, &[attack_roll, 5, 5]);
        let duelist_id: CombatantID = showdown.other_ids[0];
        showdown.attack_with(showdown.caster_id, duelist_id);
        assert_eq!(showdown.damage_taken_by(duelist_id), 0);
        assert!(showdown.battle.interrupted_action().is_some());

        let answer: Intent = if is_parrying {
            Intent::Parry {
                combatant_id: duelist_id,
            }
        } else {
            Intent::DeclineReaction {
                combatant_id: duelist_id,
            }
        };
        showdown.battle.submit(answer).unwrap();
        assert_eq!(
            showdown.damage_taken_by(duelist_id),
            expected_damage,
            "{attack_roll} {is_parrying}"
        );
        assert_eq!(
            showdown.combatant(duelist_id).has_used_reaction(),
            is_parrying
        );
        showdown.assert_replay_matches(Edition::Srd51);
    }
}

#[test]
fn a_parry_is_not_offered_against_arrows_or_without_a_reaction() {
    let bow: AttackRange = AttackRange::Ranged {
        normal_range_in_feet: 60,
        long_range_in_feet: 120,
    };
    let archer: StatBlockBuilder = StatBlockBuilder::new("Archer").attack_range(bow);
    let mut shot: Showdown = against_a_duelist(archer, 4, &[16, 5]);
    shot.attack_with(shot.caster_id, shot.other_ids[0]);
    assert!(shot.battle.interrupted_action().is_none());

    let fighter: StatBlockBuilder =
        StatBlockBuilder::new("Fighter").attacks_tradable_for_maneuvers(2);
    let mut exchange: Showdown = against_a_duelist(fighter, 1, &[16, 16, 5]);
    let duelist_id: CombatantID = exchange.other_ids[0];
    exchange.attack_with(exchange.caster_id, duelist_id);
    exchange
        .battle
        .submit(Intent::Parry {
            combatant_id: duelist_id,
        })
        .unwrap();
    exchange.attack_with(exchange.caster_id, duelist_id);
    assert!(exchange.battle.interrupted_action().is_none());
    assert_eq!(exchange.damage_taken_by(duelist_id), 8);
    assert!(
        exchange
            .battle
            .submit(Intent::Parry {
                combatant_id: duelist_id,
            })
            .is_err()
    );
}

#[test]
fn touching_a_burning_creature_hurts_but_shooting_it_does_not() {
    let burning: StatBlock = StatBlockBuilder::new("Burning")
        .hit_points(60)
        .creature_trait(CreatureTrait::PunishingTouch {
            name: String::from("Fire Form"),
            effects: vec![damage("1d10", DamageType::Fire)],
        })
        .build();
    let bow: AttackRange = AttackRange::Ranged {
        normal_range_in_feet: 60,
        long_range_in_feet: 120,
    };
    for (attacker, distance_in_cells, expected_damage) in [
        (StatBlockBuilder::new("Fighter").hit_points(40), 1, 6),
        (
            StatBlockBuilder::new("Archer")
                .hit_points(40)
                .attack_range(bow),
            4,
            0,
        ),
    ] {
        let mut showdown: Showdown = against(
            attacker,
            burning.clone(),
            Showdown::cell(10 + distance_in_cells, 10),
            &[15, 5, 6],
        );
        showdown.attack_with(showdown.caster_id, showdown.other_ids[0]);
        assert_eq!(
            showdown.damage_taken_by(showdown.caster_id),
            expected_damage
        );
    }
}

#[test]
fn an_aura_hurts_whoever_starts_a_turn_in_it() {
    let burning: StatBlockBuilder =
        StatBlockBuilder::new("Burning").creature_trait(CreatureTrait::Aura {
            name: String::from("Heat"),
            radius_in_feet: 10,
            is_on_own_turn: false,
            is_sparing_allies: true,
            effects: vec![damage("1d6", DamageType::Fire)],
        });
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        burning,
        vec![
            (
                Showdown::ENEMY_SIDE,
                Showdown::sturdy("Near"),
                Showdown::cell(12, 10),
            ),
            (
                Showdown::ENEMY_SIDE,
                Showdown::sturdy("Far"),
                Showdown::cell(15, 10),
            ),
            (
                Showdown::CASTER_SIDE,
                Showdown::sturdy("Friend"),
                Showdown::cell(9, 10),
            ),
        ],
        &[4],
    );
    showdown.end_turns_until_the_caster_acts_again();
    let damage_taken: Vec<u32> = showdown
        .other_ids
        .iter()
        .map(|combatant_id: &CombatantID| showdown.damage_taken_by(*combatant_id))
        .collect();
    assert_eq!(damage_taken, vec![4, 0, 0]);
    showdown.assert_replay_matches(Edition::Srd52);
}

#[test]
fn a_death_burst_happens_once_and_can_set_off_others() {
    let bomb = |name: &str| -> StatBlockBuilder {
        StatBlockBuilder::new(name)
            .hit_points(5)
            .creature_trait(CreatureTrait::DeathBurst {
                name: String::from("Death Burst"),
                radius_in_feet: 5,
                effects: vec![damage("1d6", DamageType::Fire)],
            })
    };
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd51,
        bomb("First"),
        vec![
            (
                Showdown::CASTER_SIDE,
                bomb("Second").build(),
                Showdown::cell(11, 10),
            ),
            (
                Showdown::ENEMY_SIDE,
                Showdown::sturdy("Enemy"),
                Showdown::cell(12, 10),
            ),
        ],
        &[6, 5],
    );
    showdown.deal_damage(showdown.caster_id, 5);
    assert_eq!(showdown.caster().life_state(), LifeState::Dead);
    assert_eq!(
        showdown.combatant(showdown.other_ids[0]).life_state(),
        LifeState::Dead
    );
    assert_eq!(showdown.damage_taken_by(showdown.other_ids[1]), 5);
    showdown.assert_replay_matches(Edition::Srd51);
}

#[test]
fn legendary_resistance_is_kept_for_saves_that_impose_conditions() {
    let dragon: StatBlock = StatBlockBuilder::new("Dragon")
        .hit_points(60)
        .creature_trait(CreatureTrait::LegendaryResistance)
        .resource(LEGENDARY_RESISTANCE, 1)
        .build();
    let hold: Vec<Effect> = vec![Effect::ApplyCondition {
        condition: ConditionKind::Paralyzed,
        duration: ConditionDuration::UntilRemoved,
    }];
    for (failure_effects, expected_uses_left) in
        [(hold, 0), (vec![damage("1d6", DamageType::Cold)], 1)]
    {
        let curse: SpecialActionBuilder = SpecialActionBuilder::new("Curse")
            .range(60)
            .effect(save_or(15, failure_effects));
        let mut showdown: Showdown = against(
            StatBlockBuilder::new("Mage").special_action(curse.build()),
            dragon.clone(),
            Showdown::cell(12, 10),
            &[2, 3],
        );
        showdown.use_on(0, &[showdown.other_ids[0]]).unwrap();
        assert!(!showdown.has_condition(showdown.other_ids[0], Condition::Paralyzed));
        assert_eq!(
            showdown
                .combatant(showdown.other_ids[0])
                .resource_count(LEGENDARY_RESISTANCE),
            expected_uses_left
        );
    }
}

#[test]
fn an_innate_spell_uses_its_daily_uses_instead_of_slots() {
    let bolt: Spell = SpellBuilder::inflict_wounds().build();
    let spell_level: u32 = bolt.level;
    let caster: StatBlockBuilder = StatBlockBuilder::new("Fiend")
        .resource("Bolt", 1)
        .spellcasting(Spellcasting {
            ability: Ability::Charisma,
            caster_level: 5,
            spell_slots: SpellSlots::from_first_level(&[]),
            innate_castings: vec![InnateCasting {
                spell_id: bolt.id.clone(),
                casting_level: spell_level,
                resource_cost: Some(ResourceCost {
                    resource: String::from("Bolt"),
                    amount: 1,
                }),
            }],
            spells: vec![bolt.clone()],
        });
    let mut showdown: Showdown = against(
        caster,
        Showdown::sturdy("Enemy"),
        Showdown::cell(11, 10),
        &[15, 3, 3, 3],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    assert_eq!(
        showdown.caster().castable_levels_of(&bolt),
        vec![spell_level]
    );
    showdown.cast_on(0, spell_level, &[enemy_id]).unwrap();
    assert!(showdown.damage_taken_by(enemy_id) > 0);
    assert!(showdown.caster().castable_levels_of(&bolt).is_empty());
    showdown.end_turns_until_the_caster_acts_again();
    assert!(showdown.cast_on(0, spell_level, &[enemy_id]).is_err());
}

#[test]
fn a_special_action_can_replace_part_of_the_multiattack() {
    let shriek: SpecialActionBuilder = SpecialActionBuilder::new("Shriek")
        .cost(SpecialActionCost::PartOfMultiattack {
            replaced_attack_count: 1,
        })
        .range(30)
        .effect(damage("1d4", DamageType::Psychic));
    let mut showdown: Showdown = against(
        StatBlockBuilder::new("Horror")
            .multiattack_part(&["Longsword"], 2)
            .special_action(shriek.build()),
        Showdown::sturdy("Enemy"),
        Showdown::cell(11, 10),
        &[2, 15, 3],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.use_on(0, &[enemy_id]).unwrap();
    showdown.attack_with(showdown.caster_id, enemy_id);
    let rejected: Result<Vec<BattleEvent>, RuleViolation> = showdown.use_on(0, &[enemy_id]);
    assert!(rejected.is_err());
    assert_eq!(showdown.damage_taken_by(enemy_id), 8);
}

#[test]
fn a_special_action_named_in_the_multiattack_is_used_along_with_the_attacks() {
    let crush: SpecialActionBuilder = SpecialActionBuilder::new("Crush")
        .range(5)
        .effect(damage("1d4", DamageType::Bludgeoning));
    let mut showdown: Showdown = against(
        StatBlockBuilder::new("Horror")
            .multiattack_part(&["Longsword"], 1)
            .multiattack_part(&["Crush"], 1)
            .special_action(crush.build()),
        Showdown::sturdy("Enemy"),
        Showdown::cell(11, 10),
        &[15, 3, 2],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.attack_with(showdown.caster_id, enemy_id);
    showdown.use_on(0, &[enemy_id]).unwrap();
    assert!(showdown.use_on(0, &[enemy_id]).is_err());
    assert_eq!(showdown.damage_taken_by(enemy_id), 8);
}

#[test]
fn an_attack_uses_up_the_most_specific_part_of_the_multiattack_first() {
    let breath: SpecialActionBuilder = SpecialActionBuilder::new("Breath")
        .range(30)
        .effect(damage("1d4", DamageType::Cold));
    let mut showdown: Showdown = against(
        StatBlockBuilder::new("Dragon")
            .multiattack_part(&["Longsword", "Breath"], 1)
            .multiattack_part(&["Longsword"], 1)
            .special_action(breath.build()),
        Showdown::sturdy("Enemy"),
        Showdown::cell(11, 10),
        &[15, 3, 2],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.attack_with(showdown.caster_id, enemy_id);
    showdown.use_on(0, &[enemy_id]).unwrap();
    assert_eq!(showdown.damage_taken_by(enemy_id), 8);
    assert!(showdown.use_on(0, &[enemy_id]).is_err());
}

#[test]
fn a_spell_named_in_the_multiattack_replaces_an_attack() {
    let bolt: Spell = SpellBuilder::inflict_wounds().build();
    let mut showdown: Showdown = against(
        Showdown::caster_with(vec![bolt.clone()], 5)
            .multiattack_part(&["Longsword"], 1)
            .multiattack_part(&["Longsword", &bolt.name], 1),
        Showdown::sturdy("Enemy"),
        Showdown::cell(11, 10),
        &[15, 3, 15, 3, 3, 3],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.attack_with(showdown.caster_id, enemy_id);
    showdown.cast_on(0, 1, &[enemy_id]).unwrap();
    assert!(showdown.cast_on(0, 1, &[enemy_id]).is_err());
}

#[test]
fn an_area_can_spare_the_allies_of_its_user() {
    let presence: SpecialActionBuilder = SpecialActionBuilder::new("Presence")
        .targeting(ActionTargeting::Area {
            shape: AreaShape::Emanation { radius_in_feet: 30 },
            is_sparing_allies: true,
        })
        .effect(damage("1d4", DamageType::Psychic));
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd51,
        StatBlockBuilder::new("Dragon").special_action(presence.build()),
        vec![
            (
                Showdown::ENEMY_SIDE,
                Showdown::sturdy("Enemy"),
                Showdown::cell(12, 10),
            ),
            (
                Showdown::CASTER_SIDE,
                Showdown::sturdy("Friend"),
                Showdown::cell(9, 10),
            ),
        ],
        &[3],
    );
    showdown
        .use_special_action(showdown.caster_id, 0, ActionAim::Oneself)
        .unwrap();
    assert_eq!(showdown.damage_taken_by(showdown.other_ids[0]), 3);
    assert_eq!(showdown.damage_taken_by(showdown.other_ids[1]), 0);
}

#[test]
fn creatures_move_with_their_flying_speed_and_fish_with_their_swimming_speed() {
    for (walking_speed, special_speed, expected_speed) in [
        (30, (MovementKind::Flying, 60), 60),
        (30, (MovementKind::Swimming, 60), 30),
        (0, (MovementKind::Swimming, 40), 40),
    ] {
        let mut stat_block: StatBlock = Showdown::sturdy("Creature");
        stat_block.speed_in_feet = walking_speed;
        stat_block.special_speeds = vec![SpecialSpeed {
            movement_kind: special_speed.0,
            in_feet: special_speed.1,
        }];
        assert_eq!(stat_block.usual_speed_in_feet(), expected_speed);
    }
}

#[test]
fn a_pull_brings_the_target_next_to_the_puller() {
    let roper: StatBlockBuilder = StatBlockBuilder::new("Roper")
        .attack_range(AttackRange::Melee { reach_in_feet: 50 })
        .hit_effects(vec![
            damage("1d4", DamageType::Bludgeoning),
            Effect::Pull {
                distance_in_feet: 25,
            },
        ]);
    for (distance_in_cells, expected_column) in [(8, 13), (3, 11)] {
        let mut showdown: Showdown = against(
            roper.clone(),
            Showdown::sturdy("Enemy"),
            Showdown::cell(10 + distance_in_cells, 10),
            &[15, 2],
        );
        showdown.attack_with(showdown.caster_id, showdown.other_ids[0]);
        assert_eq!(
            showdown.combatant(showdown.other_ids[0]).position(),
            Showdown::cell(expected_column, 10)
        );
    }
}

fn petrifying_gaze() -> SpecialActionBuilder {
    SpecialActionBuilder::new("Petrifying Gaze")
        .range(30)
        .effect(Effect::StartLastingEffects {
            lasting_effect_group: LastingEffectGroup {
                effect_id: String::from("Petrifying Gaze"),
                duration: EffectDuration::Rounds { count: 10 },
                effects: vec![LastingEffect::ImposeCondition {
                    condition: ConditionKind::Restrained,
                }],
                repeated_saving_throw: Some(SavingThrow {
                    ability: Ability::Constitution,
                    difficulty_class: 12,
                }),
                effects_of_failing_again: vec![Effect::ApplyCondition {
                    condition: ConditionKind::Petrified,
                    duration: ConditionDuration::UntilRemoved,
                }],
                escape_check: None,
                end_triggers: Vec::new(),
            },
        })
}

#[test]
fn an_effect_can_get_worse_when_its_target_fails_the_saving_throw_again() {
    for (die_result, is_petrified) in [(2, true), (18, false)] {
        let mut showdown: Showdown = against(
            StatBlockBuilder::new("Basilisk").special_action(petrifying_gaze().build()),
            Showdown::sturdy("Enemy"),
            Showdown::cell(11, 10),
            &[die_result],
        );
        let enemy_id: CombatantID = showdown.other_ids[0];
        showdown.use_on(0, &[enemy_id]).unwrap();
        assert!(showdown.has_condition(enemy_id, Condition::Restrained));
        showdown.end_turns_until_the_caster_acts_again();
        assert!(!showdown.has_condition(enemy_id, Condition::Restrained));
        assert_eq!(
            showdown.has_condition(enemy_id, Condition::Petrified),
            is_petrified
        );
    }
}

#[test]
fn the_dungeon_master_can_end_an_effect() {
    let mut showdown: Showdown = against(
        StatBlockBuilder::new("Basilisk").special_action(petrifying_gaze().build()),
        Showdown::sturdy("Enemy"),
        Showdown::cell(11, 10),
        &[],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.use_on(0, &[enemy_id]).unwrap();
    let command: DungeonMasterCommand = DungeonMasterCommand::EndEffect {
        combatant_id: enemy_id,
        source: EffectSource {
            combatant_id: showdown.caster_id,
            action_option: ActionOption::SpecialAction {
                special_action_index: 0,
            },
        },
    };
    showdown
        .battle
        .submit_dungeon_master_command(command.clone())
        .unwrap();
    assert!(!showdown.has_condition(enemy_id, Condition::Restrained));
    assert_eq!(
        showdown.battle.submit_dungeon_master_command(command),
        Err(RuleViolation::NotUnderEffect {
            combatant_id: enemy_id
        })
    );
}

#[test]
fn martial_advantage_needs_an_ally_next_to_the_target() {
    let martial_advantage: CreatureTrait = CreatureTrait::ExtraDamageOncePerTurn {
        name: String::from("Martial Advantage"),
        dice: DiceExpression::parse("2d6").unwrap(),
        damage_type: None,
        is_target_wounded: false,
        is_ally_next_to_target: true,
    };
    for (friend_column, expected_damage) in [(12, 11), (18, 6)] {
        let mut showdown: Showdown = Showdown::start(
            Edition::Srd51,
            StatBlockBuilder::new("Hobgoblin").creature_trait(martial_advantage.clone()),
            vec![
                (
                    Showdown::ENEMY_SIDE,
                    Showdown::sturdy("Enemy"),
                    Showdown::cell(11, 10),
                ),
                (
                    Showdown::CASTER_SIDE,
                    Showdown::sturdy("Friend"),
                    Showdown::cell(friend_column, 10),
                ),
            ],
            &[15, 3, 2, 3],
        );
        let enemy_id: CombatantID = showdown.other_ids[0];
        showdown.attack_with(showdown.caster_id, enemy_id);
        assert_eq!(showdown.damage_taken_by(enemy_id), expected_damage);
    }
}

#[test]
fn an_effect_can_end_with_the_grapple_that_causes_it() {
    let crushing_chain: SpecialActionBuilder = SpecialActionBuilder::new("Crushing Chain")
        .range(5)
        .effect(Effect::ApplyCondition {
            condition: ConditionKind::Grappled,
            duration: ConditionDuration::UntilEscaped {
                difficulty_class: Some(12),
            },
        })
        .effect(Effect::StartLastingEffects {
            lasting_effect_group: LastingEffectGroup {
                effect_id: String::from("Crushing Chain"),
                duration: EffectDuration::Rounds { count: 600 },
                effects: vec![LastingEffect::EachTurn {
                    moment: TurnMoment::Start,
                    effects: vec![damage("2d6", DamageType::Piercing)],
                }],
                repeated_saving_throw: None,
                effects_of_failing_again: Vec::new(),
                escape_check: None,
                end_triggers: vec![EffectEndTrigger::GrappleBySourceEnds],
            },
        });
    let mut showdown: Showdown = against(
        StatBlockBuilder::new("Devil").special_action(crushing_chain.build()),
        Showdown::sturdy("Enemy"),
        Showdown::cell(11, 10),
        &[3, 4],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.use_on(0, &[enemy_id]).unwrap();
    showdown.end_turns_until_the_caster_acts_again();
    assert_eq!(showdown.damage_taken_by(enemy_id), 7);

    showdown
        .battle
        .submit_dungeon_master_command(DungeonMasterCommand::RemoveCondition {
            combatant_id: enemy_id,
            condition: Condition::Grappled {
                grappler_id: showdown.caster_id,
            },
        })
        .unwrap();
    showdown.end_turns_until_the_caster_acts_again();
    assert_eq!(showdown.damage_taken_by(enemy_id), 7);
}
