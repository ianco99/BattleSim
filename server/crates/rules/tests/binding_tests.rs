mod fixtures;

use fixtures::StatBlockBuilder;
use rules::actions::ActionCost;
use rules::attacks::{AttackRange, DamageAffinities, DamageType};
use rules::battlefields::{GridBattlefield, Position};
use rules::combat::{Battle, BattleEvent, DungeonMasterCommand, Intent, RuleViolation};
use rules::combatants::{Ability, AbilityCheck, Combatant, CombatantID, SideID};
use rules::conditions::{Binding, Condition, ConditionDuration, ConditionKind};
use rules::dice::{D20Roll, DiceExpression, DiceRoller};
use rules::effects::Effect;
use rules::rulesets::Edition;

const HIT: u32 = 15;
const MISS: u32 = 2;
const WEB_HIT_POINTS: u32 = 5;
const STRENGTH_CHECK: AbilityCheck = AbilityCheck {
    ability: Ability::Strength,
    difficulty_class: 12,
    skill: None,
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

fn web(escape_check: Option<AbilityCheck>) -> Effect {
    Effect::ApplyCondition {
        condition: ConditionKind::Restrained,
        duration: ConditionDuration::UntilFreed {
            escape_check,
            binding: Binding {
                name: String::from("web"),
                armor_class: 10,
                hit_points: WEB_HIT_POINTS,
                damage_affinities: DamageAffinities {
                    vulnerabilities: vec![DamageType::Fire],
                    immunities: vec![DamageType::Bludgeoning],
                    ..DamageAffinities::default()
                },
            },
        },
    }
}

fn hero() -> StatBlockBuilder {
    StatBlockBuilder::new("Hero").hit_points(50)
}

struct Ambush {
    battle: Battle,
    spider_id: CombatantID,
    hero_id: CombatantID,
    friend_id: CombatantID,
}

impl Ambush {
    fn start(
        hero: StatBlockBuilder,
        escape_check: Option<AbilityCheck>,
        extra_die_results: &[u32],
    ) -> Ambush {
        let mut die_results: Vec<u32> = vec![20, 10, 1, HIT];
        die_results.extend_from_slice(extra_die_results);
        let mut battle: Battle = Battle::new(
            Edition::Srd51.create_ruleset(),
            Box::new(GridBattlefield::new(20, 20)),
            DiceRoller::preset(die_results),
        );
        let spider_id: CombatantID = battle
            .add_combatant(
                SideID::new(1),
                StatBlockBuilder::new("Spider")
                    .hit_points(50)
                    .attack_range(AttackRange::Ranged {
                        normal_range_in_feet: 30,
                        long_range_in_feet: 60,
                    })
                    .hit_effects(vec![web(escape_check)])
                    .build(),
                cell(5, 0),
            )
            .unwrap();
        let hero_id: CombatantID = battle
            .add_combatant(SideID::new(0), hero.build(), cell(0, 0))
            .unwrap();
        let friend_id: CombatantID = battle
            .add_combatant(
                SideID::new(0),
                StatBlockBuilder::new("Friend").hit_points(50).build(),
                cell(0, 1),
            )
            .unwrap();
        battle.start().unwrap();
        battle
            .submit(Intent::Attack {
                attacker_id: spider_id,
                target_id: hero_id,
                attack_index: 0,
            })
            .unwrap();
        battle
            .submit(Intent::EndTurn {
                combatant_id: spider_id,
            })
            .unwrap();
        Ambush {
            battle,
            spider_id,
            hero_id,
            friend_id,
        }
    }

    fn hero(&self) -> &Combatant {
        self.battle.combatant(self.hero_id).unwrap()
    }

    fn is_hero_restrained(&self) -> bool {
        self.hero().conditions().has(Condition::Restrained)
    }

    fn web_hit_points(&self) -> u32 {
        self.hero()
            .conditions()
            .find_apart_from_effects(Condition::Restrained)
            .unwrap()
            .ending()
            .binding()
            .unwrap()
            .hit_points
    }

    fn break_free(&mut self) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::BreakFree {
            combatant_id: self.hero_id,
            condition: Condition::Restrained,
        })
    }

    fn attack_web(&mut self, attacker_id: CombatantID) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::AttackBinding {
            attacker_id,
            bound_combatant_id: self.hero_id,
            condition: Condition::Restrained,
            attack_index: 0,
        })
    }

    fn end_turn_of(&mut self, combatant_id: CombatantID) {
        self.battle
            .submit(Intent::EndTurn { combatant_id })
            .unwrap();
    }
}

#[test]
fn a_successful_check_breaks_the_web() {
    let mut ambush: Ambush = Ambush::start(hero().strength(14), Some(STRENGTH_CHECK), &[10]);
    assert!(ambush.is_hero_restrained());

    ambush.break_free().unwrap();

    assert!(!ambush.is_hero_restrained());
    assert!(ambush.battle.active_turns()[0].has_used_action());
}

#[test]
fn a_failed_check_costs_the_action_and_changes_nothing_else() {
    let mut ambush: Ambush = Ambush::start(hero().strength(14), Some(STRENGTH_CHECK), &[9]);

    ambush.break_free().unwrap();

    assert!(ambush.is_hero_restrained());
    assert_eq!(
        ambush.break_free(),
        Err(RuleViolation::ActionAlreadyUsed {
            combatant_id: ambush.hero_id
        })
    );
}

#[test]
fn a_poisoned_creature_struggles_with_disadvantage() {
    let mut ambush: Ambush = Ambush::start(hero(), Some(STRENGTH_CHECK), &[20, 11]);
    ambush
        .battle
        .submit_dungeon_master_command(DungeonMasterCommand::ApplyCondition {
            combatant_id: ambush.hero_id,
            condition: Condition::Poisoned,
        })
        .unwrap();

    ambush.break_free().unwrap();

    assert!(ambush.is_hero_restrained());
}

#[test]
fn a_web_without_an_escape_check_has_to_be_destroyed() {
    let mut ambush: Ambush = Ambush::start(hero(), None, &[]);

    assert_eq!(
        ambush.break_free(),
        Err(RuleViolation::NoEscapeCheck {
            combatant_id: ambush.hero_id,
            condition: Condition::Restrained,
        })
    );
}

#[test]
fn a_creature_that_is_not_held_cannot_break_free() {
    let mut ambush: Ambush = Ambush::start(hero(), Some(STRENGTH_CHECK), &[]);

    assert_eq!(
        ambush.battle.submit(Intent::BreakFree {
            combatant_id: ambush.hero_id,
            condition: Condition::Paralyzed,
        }),
        Err(RuleViolation::DoesNotHaveCondition {
            combatant_id: ambush.hero_id,
            condition: Condition::Paralyzed,
        })
    );
}

#[test]
fn a_condition_from_the_dungeon_master_has_nothing_to_attack() {
    let mut ambush: Ambush = Ambush::start(hero(), Some(STRENGTH_CHECK), &[]);
    ambush
        .battle
        .submit_dungeon_master_command(DungeonMasterCommand::ApplyCondition {
            combatant_id: ambush.friend_id,
            condition: Condition::Restrained,
        })
        .unwrap();

    assert_eq!(
        ambush.battle.submit(Intent::AttackBinding {
            attacker_id: ambush.hero_id,
            bound_combatant_id: ambush.friend_id,
            condition: Condition::Restrained,
            attack_index: 0,
        }),
        Err(RuleViolation::NoBindingToAttack {
            combatant_id: ambush.friend_id,
            condition: Condition::Restrained,
        })
    );
}

#[test]
fn enough_damage_destroys_the_web_and_leaves_the_creature_unharmed() {
    let mut ambush: Ambush = Ambush::start(
        hero().hit_effects(vec![damage("1d8", DamageType::Slashing)]),
        None,
        &[HIT, HIT, 5],
    );

    ambush.attack_web(ambush.hero_id).unwrap();

    assert!(!ambush.is_hero_restrained());
    assert_eq!(ambush.hero().hit_points().current(), 50);
}

#[test]
fn a_damaged_web_keeps_its_remaining_hit_points() {
    let mut ambush: Ambush = Ambush::start(
        hero().hit_effects(vec![damage("1d8", DamageType::Slashing)]),
        None,
        &[HIT, HIT, 4, HIT, 1],
    );

    ambush.attack_web(ambush.hero_id).unwrap();
    assert!(ambush.is_hero_restrained());
    assert_eq!(ambush.web_hit_points(), 1);

    ambush.end_turn_of(ambush.hero_id);
    ambush.attack_web(ambush.friend_id).unwrap();
    assert!(!ambush.is_hero_restrained());
}

#[test]
fn the_web_has_its_own_armor_class_and_damage_affinities() {
    let mut fiery: Ambush = Ambush::start(
        hero().hit_effects(vec![damage("1d4", DamageType::Fire)]),
        None,
        &[10, 10, 3],
    );
    fiery.attack_web(fiery.hero_id).unwrap();
    assert!(!fiery.is_hero_restrained());

    let mut blunt: Ambush = Ambush::start(
        hero().hit_effects(vec![damage("1d12", DamageType::Bludgeoning)]),
        None,
        &[10, 10, 12],
    );
    blunt.attack_web(blunt.hero_id).unwrap();
    assert_eq!(blunt.web_hit_points(), WEB_HIT_POINTS);

    let mut missed: Ambush = Ambush::start(hero(), None, &[9, 9]);
    missed.attack_web(missed.hero_id).unwrap();
    assert_eq!(missed.web_hit_points(), WEB_HIT_POINTS);
}

#[test]
fn being_restrained_hinders_attacks_on_the_web_but_not_those_of_a_friend() {
    let mut ambush: Ambush = Ambush::start(hero(), None, &[MISS, MISS, MISS]);

    let events_of_hero: Vec<BattleEvent> = ambush.attack_web(ambush.hero_id).unwrap();
    ambush.end_turn_of(ambush.hero_id);
    let events_of_friend: Vec<BattleEvent> = ambush.attack_web(ambush.friend_id).unwrap();

    assert!(matches!(
        web_attack_roll_in(&events_of_hero),
        D20Roll::Disadvantage { .. }
    ));
    assert!(matches!(
        web_attack_roll_in(&events_of_friend),
        D20Roll::Normal { .. }
    ));
}

fn web_attack_roll_in(events: &[BattleEvent]) -> D20Roll {
    for event in events {
        if let BattleEvent::BindingAttackRolled { attack_roll, .. } = event {
            return *attack_roll;
        }
    }
    panic!("nobody attacked the web");
}

#[test]
fn an_attack_on_the_web_uses_the_action_and_needs_reach() {
    let mut ambush: Ambush = Ambush::start(hero(), None, &[MISS, MISS]);
    ambush.attack_web(ambush.hero_id).unwrap();
    assert_eq!(
        ambush.attack_web(ambush.hero_id),
        Err(RuleViolation::ActionAlreadyUsed {
            combatant_id: ambush.hero_id
        })
    );

    ambush.end_turn_of(ambush.hero_id);
    ambush
        .battle
        .submit(Intent::Move {
            combatant_id: ambush.friend_id,
            waypoints: vec![cell(0, 3)],
        })
        .unwrap();
    assert_eq!(
        ambush.attack_web(ambush.friend_id),
        Err(RuleViolation::TargetOutOfRange {
            target_id: ambush.hero_id,
            distance_in_feet: 15,
            attack_range: AttackRange::Melee { reach_in_feet: 5 },
        })
    );
}

#[test]
fn attacks_on_the_web_are_part_of_a_multiattack() {
    let mut ambush: Ambush = Ambush::start(
        hero()
            .attack_name("Blade")
            .hit_effects(vec![damage("1d4", DamageType::Slashing)])
            .multiattack_part(&["Blade"], 2),
        None,
        &[HIT, HIT, 2, HIT, HIT, 3],
    );

    ambush.attack_web(ambush.hero_id).unwrap();
    ambush.attack_web(ambush.hero_id).unwrap();

    assert!(!ambush.is_hero_restrained());
}

#[test]
fn a_web_lasts_until_somebody_breaks_it() {
    let mut ambush: Ambush = Ambush::start(hero(), Some(STRENGTH_CHECK), &[]);

    for _ in 0..3 {
        ambush.end_turn_of(ambush.hero_id);
        ambush.end_turn_of(ambush.friend_id);
        ambush.end_turn_of(ambush.spider_id);
    }

    assert!(ambush.is_hero_restrained());
}

#[test]
fn a_replay_remembers_the_damage_to_the_web() {
    let mut ambush: Ambush = Ambush::start(
        hero().hit_effects(vec![damage("1d8", DamageType::Slashing)]),
        Some(STRENGTH_CHECK),
        &[HIT, HIT, 3],
    );
    ambush.attack_web(ambush.hero_id).unwrap();

    let replayed_battle: Battle = Battle::replay(
        Edition::Srd51.create_ruleset(),
        Box::new(GridBattlefield::new(20, 20)),
        DiceRoller::preset(vec![]),
        ambush.battle.event_log(),
    );

    assert_eq!(ambush.web_hit_points(), 2);
    assert_eq!(
        replayed_battle.combatant(ambush.hero_id).unwrap(),
        ambush.hero()
    );
}

#[test]
fn a_blinded_friend_attacks_the_web_with_disadvantage() {
    let mut ambush: Ambush = Ambush::start(hero(), None, &[MISS, MISS]);
    ambush
        .battle
        .submit_dungeon_master_command(DungeonMasterCommand::ApplyCondition {
            combatant_id: ambush.friend_id,
            condition: Condition::Blinded,
        })
        .unwrap();
    ambush.end_turn_of(ambush.hero_id);

    let events: Vec<BattleEvent> = ambush.attack_web(ambush.friend_id).unwrap();

    assert!(matches!(
        web_attack_roll_in(&events),
        D20Roll::Disadvantage { .. }
    ));
}

#[test]
fn attacking_the_web_gives_away_a_hidden_attacker() {
    let mut ambush: Ambush = Ambush::start(hero(), None, &[20, HIT, 8]);
    ambush.end_turn_of(ambush.hero_id);
    ambush
        .battle
        .submit(Intent::Hide {
            combatant_id: ambush.friend_id,
            action_cost: ActionCost::Action,
        })
        .unwrap();
    ambush.end_turn_of(ambush.friend_id);
    ambush.end_turn_of(ambush.spider_id);
    ambush.end_turn_of(ambush.hero_id);
    assert!(
        ambush
            .battle
            .combatant(ambush.friend_id)
            .unwrap()
            .hiding_stealth_total()
            .is_some()
    );

    ambush.attack_web(ambush.friend_id).unwrap();

    assert!(
        ambush
            .battle
            .combatant(ambush.friend_id)
            .unwrap()
            .hiding_stealth_total()
            .is_none()
    );
}
