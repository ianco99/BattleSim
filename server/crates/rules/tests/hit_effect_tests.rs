mod fixtures;

use fixtures::StatBlockBuilder;
use rules::actions::ActionCost;
use rules::attacks::{DamageAdjustment, DamageAffinities, DamagePart, DamageType};
use rules::battlefields::{GridBattlefield, Position};
use rules::combat::{Battle, BattleEvent, DungeonMasterCommand, Intent, RuleViolation};
use rules::combatants::{
    Ability, Combatant, CombatantID, CreatureSize, CreatureType, LifeState, SavingThrow, SideID,
};
use rules::conditions::{Condition, ConditionDuration, ConditionKind};
use rules::dice::{DiceExpression, DiceRoller};
use rules::effects::{Effect, EffectRequirement};
use rules::rulesets::Edition;

const ATTACKER: u32 = 0;
const DEFENDER: u32 = 1;
const HIT_POINTS: u32 = 50;
const HIT: u32 = 15;
const MISSING_ROLL: u32 = 2;
const CONSTITUTION_SAVE: SavingThrow = SavingThrow {
    ability: Ability::Constitution,
    difficulty_class: 12,
};
const DEXTERITY_SAVE: SavingThrow = SavingThrow {
    ability: Ability::Dexterity,
    difficulty_class: 12,
};

fn cell(column: u32, row: u32) -> Position {
    GridBattlefield::position_of_cell(column, row)
}

fn damage(dice: &str, damage_type: DamageType) -> Effect {
    Effect::Damage {
        dice: DiceExpression::parse(dice).unwrap(),
        damage_type,
    }
}

fn condition(condition: ConditionKind, duration: ConditionDuration) -> Effect {
    Effect::ApplyCondition {
        condition,
        duration,
    }
}

fn save_or(saving_throw: SavingThrow, failure_effects: Vec<Effect>) -> Effect {
    Effect::RequireSavingThrow {
        saving_throw,
        failure_effects,
        is_damage_halved_on_success: false,
    }
}

fn save_for_half(saving_throw: SavingThrow, failure_effects: Vec<Effect>) -> Effect {
    Effect::RequireSavingThrow {
        saving_throw,
        failure_effects,
        is_damage_halved_on_success: true,
    }
}

fn paralyzed_until_saved(maximum_turns: u32) -> Effect {
    condition(
        ConditionKind::Paralyzed,
        ConditionDuration::UntilSaved {
            saving_throw: CONSTITUTION_SAVE,
            maximum_turns,
        },
    )
}

fn attacker_with(hit_effects: Vec<Effect>) -> StatBlockBuilder {
    StatBlockBuilder::new("Attacker")
        .hit_points(HIT_POINTS)
        .hit_effects(hit_effects)
}

fn defender() -> StatBlockBuilder {
    StatBlockBuilder::new("Defender").hit_points(HIT_POINTS)
}

struct Duel {
    battle: Battle,
    attacker_id: CombatantID,
    defender_id: CombatantID,
}

impl Duel {
    fn start(
        attacker: StatBlockBuilder,
        defender: StatBlockBuilder,
        initiative_rolls: [u32; 2],
        extra_die_results: &[u32],
    ) -> Duel {
        let mut die_results: Vec<u32> = initiative_rolls.to_vec();
        die_results.extend_from_slice(extra_die_results);
        let mut battle: Battle = Battle::new(
            Edition::Srd52.create_ruleset(),
            Box::new(GridBattlefield::new(20, 20)),
            DiceRoller::preset(die_results),
        );
        let attacker_id: CombatantID = battle
            .add_combatant(SideID::new(ATTACKER), attacker.build(), cell(5, 5))
            .unwrap();
        let defender_id: CombatantID = battle
            .add_combatant(SideID::new(DEFENDER), defender.build(), cell(6, 5))
            .unwrap();
        battle.start().unwrap();
        Duel {
            battle,
            attacker_id,
            defender_id,
        }
    }

    fn attacker_first(
        attacker: StatBlockBuilder,
        defender: StatBlockBuilder,
        extra_die_results: &[u32],
    ) -> Duel {
        Duel::start(attacker, defender, [20, 1], extra_die_results)
    }

    fn attack(&mut self) -> Vec<BattleEvent> {
        self.battle
            .submit(Intent::Attack {
                attacker_id: self.attacker_id,
                target_id: self.defender_id,
                attack_index: 0,
            })
            .unwrap()
    }

    fn end_turn_of(&mut self, combatant_id: CombatantID) -> Vec<BattleEvent> {
        self.battle
            .submit(Intent::EndTurn { combatant_id })
            .unwrap()
    }

    fn command(
        &mut self,
        command: DungeonMasterCommand,
    ) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit_dungeon_master_command(command)
    }

    fn apply_to_defender(&mut self, condition: Condition) {
        self.command(DungeonMasterCommand::ApplyCondition {
            combatant_id: self.defender_id,
            condition,
        })
        .unwrap();
    }

    fn defender(&self) -> &Combatant {
        self.battle.combatant(self.defender_id).unwrap()
    }

    fn damage_taken(&self) -> u32 {
        HIT_POINTS - self.defender().hit_points().current()
    }

    fn is_defender_paralyzed(&self) -> bool {
        self.defender().conditions().has(Condition::Paralyzed)
    }
}

fn damage_parts_in(events: &[BattleEvent]) -> Vec<Vec<DamagePart>> {
    let mut every_damage_parts: Vec<Vec<DamagePart>> = Vec::new();
    for event in events {
        if let BattleEvent::DamageDealt { damage_parts, .. } = event {
            every_damage_parts.push(damage_parts.clone());
        }
    }
    every_damage_parts
}

fn affinities(
    vulnerabilities: &[DamageType],
    resistances: &[DamageType],
    immunities: &[DamageType],
) -> DamageAffinities {
    DamageAffinities {
        vulnerabilities: vulnerabilities.to_vec(),
        resistances: resistances.to_vec(),
        immunities: immunities.to_vec(),
        ..DamageAffinities::default()
    }
}

#[test]
fn vulnerabilities_resistances_and_immunities_change_the_damage_of_a_hit() {
    let fire: &[DamageType] = &[DamageType::Fire];
    for (damage_affinities, expected_damage, expected_adjustment) in [
        (affinities(&[], &[], &[]), 7, DamageAdjustment::Unchanged),
        (affinities(fire, &[], &[]), 14, DamageAdjustment::Doubled),
        (affinities(&[], fire, &[]), 3, DamageAdjustment::Halved),
        (
            affinities(fire, fire, &[]),
            6,
            DamageAdjustment::HalvedThenDoubled,
        ),
        (affinities(fire, fire, fire), 0, DamageAdjustment::Ignored),
        (
            affinities(&[DamageType::Cold], &[], &[]),
            7,
            DamageAdjustment::Unchanged,
        ),
    ] {
        let mut duel: Duel = Duel::attacker_first(
            attacker_with(vec![damage("1d8", DamageType::Fire)]),
            defender().damage_affinities(damage_affinities),
            &[HIT, 7],
        );

        let events: Vec<BattleEvent> = duel.attack();

        assert_eq!(duel.damage_taken(), expected_damage);
        assert_eq!(
            damage_parts_in(&events)[0][0].adjustment,
            expected_adjustment
        );
    }
}

#[test]
fn every_damage_type_of_a_hit_lands_at_once() {
    let mut duel: Duel = Duel::attacker_first(
        attacker_with(vec![
            damage("1d6+2", DamageType::Piercing),
            damage("1d6", DamageType::Necrotic),
        ]),
        defender().damage_affinities(affinities(&[], &[DamageType::Necrotic], &[])),
        &[HIT, 3, 5],
    );

    let events: Vec<BattleEvent> = duel.attack();

    let every_damage_parts: Vec<Vec<DamagePart>> = damage_parts_in(&events);
    assert_eq!(every_damage_parts.len(), 1);
    assert_eq!(every_damage_parts[0].len(), 2);
    assert_eq!(duel.damage_taken(), 5 + 2);
}

#[test]
fn a_hit_with_two_damage_types_costs_a_dying_creature_the_failures_of_one_hit() {
    let mut battle: Battle = Battle::new(
        Edition::Srd52.create_ruleset(),
        Box::new(GridBattlefield::new(20, 20)),
        DiceRoller::preset(vec![20, 10, 1, MISSING_ROLL, HIT, 1, 1, 1, 1]),
    );
    let attacker: StatBlockBuilder = attacker_with(vec![
        damage("1d4", DamageType::Piercing),
        damage("1d4", DamageType::Necrotic),
    ]);
    let attacker_id: CombatantID = battle
        .add_combatant(SideID::new(ATTACKER), attacker.build(), cell(5, 5))
        .unwrap();
    let dying_id: CombatantID = battle
        .add_combatant(
            SideID::new(DEFENDER),
            defender().makes_death_saving_throws().build(),
            cell(6, 5),
        )
        .unwrap();
    battle
        .add_combatant(SideID::new(DEFENDER), defender().build(), cell(15, 15))
        .unwrap();
    battle.start().unwrap();
    battle
        .submit_dungeon_master_command(DungeonMasterCommand::DealDamage {
            combatant_id: dying_id,
            amount: HIT_POINTS,
            damage_type: DamageType::Fire,
        })
        .unwrap();

    battle
        .submit(Intent::Attack {
            attacker_id,
            target_id: dying_id,
            attack_index: 0,
        })
        .unwrap();

    assert_eq!(
        battle.combatant(dying_id).unwrap().life_state(),
        LifeState::Dying {
            successes: 0,
            failures: 2
        }
    );
}

#[test]
fn a_critical_hit_doubles_the_dice_of_the_hit_but_not_of_a_saving_throw() {
    let mut duel: Duel = Duel::attacker_first(
        attacker_with(vec![
            damage("1d6", DamageType::Piercing),
            damage("1d4", DamageType::Fire),
            save_or(CONSTITUTION_SAVE, vec![damage("1d8", DamageType::Poison)]),
        ]),
        defender(),
        &[20, 6, 6, 4, 4, 1, 8],
    );

    duel.attack();

    assert_eq!(duel.damage_taken(), 12 + 8 + 8);
}

#[test]
fn some_damage_needs_the_attack_to_have_advantage() {
    let goblin_effects: Vec<Effect> = vec![
        damage("1d6", DamageType::Slashing),
        Effect::OnlyIf {
            requirement: EffectRequirement::AttackHadAdvantage,
            effects: vec![damage("1d4", DamageType::Slashing)],
        },
    ];

    let mut plain_duel: Duel =
        Duel::attacker_first(attacker_with(goblin_effects.clone()), defender(), &[HIT, 5]);
    plain_duel.attack();
    assert_eq!(plain_duel.damage_taken(), 5);

    let mut advantage_duel: Duel = Duel::attacker_first(
        attacker_with(goblin_effects),
        defender(),
        &[HIT, MISSING_ROLL, 5, 4],
    );
    advantage_duel.apply_to_defender(Condition::Restrained);
    advantage_duel.attack();
    assert_eq!(advantage_duel.damage_taken(), 9);
}

#[test]
fn a_successful_saving_throw_halves_the_damage_and_stops_everything_else() {
    let venom: Vec<Effect> = vec![
        damage("1d8", DamageType::Piercing),
        save_for_half(
            CONSTITUTION_SAVE,
            vec![
                damage("2d8", DamageType::Poison),
                condition(ConditionKind::Poisoned, ConditionDuration::UntilRemoved),
            ],
        ),
    ];

    for (saving_throw_roll, expected_damage, is_poisoned) in [(11, 5 + 9, true), (12, 5 + 4, false)]
    {
        let mut duel: Duel = Duel::attacker_first(
            attacker_with(venom.clone()),
            defender(),
            &[HIT, 5, saving_throw_roll, 4, 5],
        );

        duel.attack();

        assert_eq!(duel.damage_taken(), expected_damage);
        assert_eq!(
            duel.defender().conditions().has(Condition::Poisoned),
            is_poisoned
        );
    }
}

#[test]
fn a_saving_throw_adds_the_modifier_and_the_proficiency_bonus() {
    let mut duel: Duel = Duel::attacker_first(
        attacker_with(vec![save_or(
            CONSTITUTION_SAVE,
            vec![damage("1d8", DamageType::Poison)],
        )]),
        defender()
            .constitution(14)
            .proficiency_bonus(3)
            .saving_throw_proficiency(Ability::Constitution),
        &[HIT, 7],
    );

    let events: Vec<BattleEvent> = duel.attack();

    assert!(events.iter().any(|event: &BattleEvent| matches!(
        event,
        BattleEvent::SavingThrowRolled {
            saving_throw_bonus: 5,
            saving_throw_total: 12,
            is_successful: true,
            ..
        }
    )));
    assert_eq!(duel.damage_taken(), 0);
}

#[test]
fn a_paralyzed_creature_fails_dexterity_saving_throws_without_rolling() {
    let mut duel: Duel = Duel::attacker_first(
        attacker_with(vec![save_or(
            DEXTERITY_SAVE,
            vec![damage("1d8", DamageType::Fire)],
        )]),
        defender(),
        &[HIT, MISSING_ROLL, 6],
    );
    duel.apply_to_defender(Condition::Paralyzed);

    let events: Vec<BattleEvent> = duel.attack();

    assert!(
        events.contains(&BattleEvent::SavingThrowFailedAutomatically {
            combatant_id: duel.defender_id,
            saving_throw: DEXTERITY_SAVE,
        })
    );
    assert_eq!(duel.damage_taken(), 6);
}

#[test]
fn a_restrained_creature_has_disadvantage_only_on_dexterity_saving_throws() {
    for (saving_throw, die_results, expected_damage) in [
        (DEXTERITY_SAVE, vec![HIT, MISSING_ROLL, 20, 1, 6], 6),
        (CONSTITUTION_SAVE, vec![HIT, MISSING_ROLL, 20], 0),
    ] {
        let mut duel: Duel = Duel::attacker_first(
            attacker_with(vec![save_or(
                saving_throw,
                vec![damage("1d8", DamageType::Fire)],
            )]),
            defender(),
            &die_results,
        );
        duel.apply_to_defender(Condition::Restrained);

        duel.attack();

        assert_eq!(duel.damage_taken(), expected_damage);
    }
}

#[test]
fn dodging_gives_advantage_on_dexterity_saving_throws() {
    let mut duel: Duel = Duel::start(
        attacker_with(vec![save_or(
            DEXTERITY_SAVE,
            vec![damage("1d8", DamageType::Fire)],
        )]),
        defender(),
        [1, 20],
        &[HIT, HIT, 1, 20],
    );
    duel.battle
        .submit(Intent::Dodge {
            combatant_id: duel.defender_id,
            action_cost: ActionCost::Action,
        })
        .unwrap();
    duel.end_turn_of(duel.defender_id);

    duel.attack();

    assert_eq!(duel.damage_taken(), 0);
}

#[test]
fn an_effect_can_depend_on_the_size_or_type_of_the_target() {
    let bite: Vec<Effect> = vec![Effect::OnlyIf {
        requirement: EffectRequirement::TargetIsNoLargerThan {
            size: CreatureSize::Medium,
        },
        effects: vec![condition(
            ConditionKind::Prone,
            ConditionDuration::UntilRemoved,
        )],
    }];
    for (size, is_knocked_prone) in [
        (CreatureSize::Small, true),
        (CreatureSize::Medium, true),
        (CreatureSize::Large, false),
    ] {
        let mut duel: Duel =
            Duel::attacker_first(attacker_with(bite.clone()), defender().size(size), &[HIT]);
        duel.attack();
        assert_eq!(
            duel.defender().conditions().has(Condition::Prone),
            is_knocked_prone
        );
    }

    let claws: Vec<Effect> = vec![Effect::OnlyIf {
        requirement: EffectRequirement::TargetIsNot {
            creature_type: CreatureType::Undead,
        },
        effects: vec![paralyzed_until_saved(10)],
    }];
    for (creature_type, is_paralyzed) in [
        (CreatureType::Humanoid, true),
        (CreatureType::Undead, false),
    ] {
        let mut duel: Duel = Duel::attacker_first(
            attacker_with(claws.clone()),
            defender().creature_type(creature_type),
            &[HIT],
        );
        duel.attack();
        assert_eq!(duel.is_defender_paralyzed(), is_paralyzed);
    }
}

#[test]
fn an_immune_creature_does_not_get_the_condition() {
    let mut duel: Duel = Duel::attacker_first(
        attacker_with(vec![condition(
            ConditionKind::Poisoned,
            ConditionDuration::UntilRemoved,
        )]),
        defender()
            .immune_to(ConditionKind::Poisoned)
            .immune_to_exhaustion(),
        &[HIT],
    );

    let events: Vec<BattleEvent> = duel.attack();

    assert!(events.contains(&BattleEvent::ConditionPrevented {
        combatant_id: duel.defender_id,
        condition: Condition::Poisoned,
    }));
    assert!(!duel.defender().conditions().has(Condition::Poisoned));
    assert_eq!(
        duel.command(DungeonMasterCommand::ApplyCondition {
            combatant_id: duel.defender_id,
            condition: Condition::Poisoned,
        }),
        Err(RuleViolation::ImmuneToCondition {
            combatant_id: duel.defender_id,
            condition: Condition::Poisoned,
        })
    );
    assert_eq!(
        duel.command(DungeonMasterCommand::SetExhaustionLevel {
            combatant_id: duel.defender_id,
            exhaustion_level: 1,
        }),
        Err(RuleViolation::ImmuneToExhaustion {
            combatant_id: duel.defender_id,
        })
    );
}

#[test]
fn a_creature_killed_by_the_damage_makes_no_saving_throw() {
    let mut duel: Duel = Duel::attacker_first(
        attacker_with(vec![
            damage("1d8", DamageType::Slashing),
            save_or(CONSTITUTION_SAVE, vec![paralyzed_until_saved(10)]),
        ]),
        defender().hit_points(5),
        &[HIT, 8],
    );

    let events: Vec<BattleEvent> = duel.attack();

    assert_eq!(duel.defender().life_state(), LifeState::Dead);
    assert!(
        !events
            .iter()
            .any(|event: &BattleEvent| matches!(event, BattleEvent::SavingThrowRolled { .. }))
    );
}

#[test]
fn a_condition_until_the_end_of_the_next_turn_lasts_through_that_turn() {
    let stun: Vec<Effect> = vec![condition(
        ConditionKind::Paralyzed,
        ConditionDuration::UntilEndOfNextTurn,
    )];

    let mut target_acts_later: Duel =
        Duel::attacker_first(attacker_with(stun.clone()), defender(), &[HIT]);
    target_acts_later.attack();
    target_acts_later.end_turn_of(target_acts_later.attacker_id);
    assert!(target_acts_later.is_defender_paralyzed());
    target_acts_later.end_turn_of(target_acts_later.defender_id);
    assert!(!target_acts_later.is_defender_paralyzed());

    let mut target_already_acted: Duel =
        Duel::start(attacker_with(stun), defender(), [1, 20], &[HIT]);
    target_already_acted.end_turn_of(target_already_acted.defender_id);
    target_already_acted.attack();
    target_already_acted.end_turn_of(target_already_acted.attacker_id);
    assert!(target_already_acted.is_defender_paralyzed());
    target_already_acted.end_turn_of(target_already_acted.defender_id);
    assert!(!target_already_acted.is_defender_paralyzed());
}

#[test]
fn a_repeated_saving_throw_at_the_end_of_a_turn_ends_the_condition() {
    let mut duel: Duel = Duel::attacker_first(
        attacker_with(vec![paralyzed_until_saved(10)]),
        defender(),
        &[HIT, 11, 12],
    );
    duel.attack();

    duel.end_turn_of(duel.attacker_id);
    duel.end_turn_of(duel.defender_id);
    assert!(duel.is_defender_paralyzed());

    duel.end_turn_of(duel.attacker_id);
    let events: Vec<BattleEvent> = duel.end_turn_of(duel.defender_id);
    assert!(!duel.is_defender_paralyzed());
    assert!(events.contains(&BattleEvent::ConditionRemoved {
        combatant_id: duel.defender_id,
        condition: Condition::Paralyzed,
        is_kept_up_by_an_effect: false,
    }));
}

#[test]
fn a_condition_with_a_turn_limit_ends_even_if_every_saving_throw_fails() {
    let mut duel: Duel = Duel::attacker_first(
        attacker_with(vec![paralyzed_until_saved(3)]),
        defender(),
        &[HIT, 1, 1],
    );
    duel.attack();

    for is_still_paralyzed in [true, true, false] {
        duel.end_turn_of(duel.attacker_id);
        duel.end_turn_of(duel.defender_id);
        assert_eq!(duel.is_defender_paralyzed(), is_still_paralyzed);
    }
}

#[test]
fn an_opportunity_attack_that_paralyzes_stops_the_move() {
    let mut duel: Duel = Duel::start(
        attacker_with(vec![condition(
            ConditionKind::Paralyzed,
            ConditionDuration::UntilEndOfNextTurn,
        )]),
        defender(),
        [1, 20],
        &[HIT],
    );
    duel.battle
        .submit(Intent::Move {
            combatant_id: duel.defender_id,
            waypoints: vec![cell(9, 5)],
        })
        .unwrap();

    duel.battle
        .submit(Intent::TakeOpportunityAttack {
            combatant_id: duel.attacker_id,
            attack_index: 0,
        })
        .unwrap();

    assert!(duel.battle.interrupted_move().is_none());
    assert_eq!(duel.defender().position(), cell(6, 5));
    duel.end_turn_of(duel.defender_id);
    assert!(duel.is_defender_paralyzed());
    duel.end_turn_of(duel.attacker_id);
    duel.end_turn_of(duel.defender_id);
    assert!(!duel.is_defender_paralyzed());
}

#[test]
fn a_replay_restores_conditions_that_wear_off() {
    let mut duel: Duel = Duel::attacker_first(
        attacker_with(vec![paralyzed_until_saved(10)]),
        defender(),
        &[HIT, 5],
    );
    duel.attack();
    duel.end_turn_of(duel.attacker_id);
    duel.end_turn_of(duel.defender_id);

    let replayed_battle: Battle = Battle::replay(
        Edition::Srd52.create_ruleset(),
        Box::new(GridBattlefield::new(20, 20)),
        DiceRoller::preset(vec![]),
        duel.battle.event_log(),
    );

    assert_eq!(
        replayed_battle.combatant(duel.defender_id).unwrap(),
        duel.defender()
    );
}
