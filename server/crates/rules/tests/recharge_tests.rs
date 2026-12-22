mod fixtures;

use fixtures::{SpecialActionBuilder, StatBlockBuilder};
use rules::actions::{
    ActionAim, ActionOption, ReadiedAction, ReadiedResponse, Recharge, SpecialActionDefinition,
};
use rules::attacks::DamageType;
use rules::battlefields::{GridBattlefield, Position};
use rules::combat::{Battle, BattleEvent, DungeonMasterCommand, Intent, RuleViolation};
use rules::combatants::{Ability, Combatant, CombatantID, SavingThrow, SideID};
use rules::conditions::Condition;
use rules::dice::{DiceExpression, DiceRoller};
use rules::effects::Effect;
use rules::rulesets::Edition;

const HIT: u32 = 15;
const FAILED_SAVE: u32 = 5;
const SUCCESSFUL_SAVE: u32 = 15;
const BITE: ActionOption = ActionOption::Attack { attack_index: 0 };
const SPIT: ActionOption = ActionOption::SpecialAction {
    special_action_index: 0,
};

fn cell(column: u32, row: u32) -> Position {
    GridBattlefield::position_of_cell(column, row)
}

fn spit() -> SpecialActionDefinition {
    SpecialActionBuilder::new("Spit")
        .range(30)
        .recharge(5)
        .effect(Effect::RequireSavingThrow {
            saving_throw: SavingThrow {
                ability: Ability::Dexterity,
                difficulty_class: 12,
            },
            failure_effects: vec![Effect::Damage {
                dice: DiceExpression::parse("2d6").unwrap(),
                damage_type: DamageType::Acid,
            }],
            is_damage_halved_on_success: true,
        })
        .build()
}

fn spitter() -> StatBlockBuilder {
    StatBlockBuilder::new("Spitter")
        .hit_points(50)
        .special_action(spit())
}

struct Standoff {
    battle: Battle,
    monster_id: CombatantID,
    hero_id: CombatantID,
}

impl Standoff {
    fn start(monster: StatBlockBuilder, hero_position: Position, dice: &[u32]) -> Standoff {
        let mut die_results: Vec<u32> = vec![20, 1];
        die_results.extend_from_slice(dice);
        let mut battle: Battle = Battle::new(
            Edition::Srd52.create_ruleset(),
            Box::new(GridBattlefield::new(20, 20)),
            DiceRoller::preset(die_results),
        );
        let monster_id: CombatantID = battle
            .add_combatant(SideID::new(0), monster.build(), cell(0, 0))
            .unwrap();
        let hero_id: CombatantID = battle
            .add_combatant(
                SideID::new(1),
                StatBlockBuilder::new("Hero").hit_points(50).build(),
                hero_position,
            )
            .unwrap();
        battle.start().unwrap();
        Standoff {
            battle,
            monster_id,
            hero_id,
        }
    }

    fn spit(&mut self) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::UseSpecialAction {
            combatant_id: self.monster_id,
            special_action_index: 0,
            aim: ActionAim::Creatures {
                target_ids: vec![self.hero_id],
            },
        })
    }

    fn bite(&mut self) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::Attack {
            attacker_id: self.monster_id,
            target_id: self.hero_id,
            attack_index: 0,
        })
    }

    fn play_round(&mut self) -> Vec<BattleEvent> {
        let mut events: Vec<BattleEvent> = Vec::new();
        for combatant_id in [self.monster_id, self.hero_id] {
            events.extend(
                self.battle
                    .submit(Intent::EndTurn { combatant_id })
                    .unwrap(),
            );
        }
        events
    }

    fn monster(&self) -> &Combatant {
        self.battle.combatant(self.monster_id).unwrap()
    }

    fn hero_hit_points(&self) -> u32 {
        self.battle
            .combatant(self.hero_id)
            .unwrap()
            .hit_points()
            .current()
    }

    fn not_recharged(&self, action_option: ActionOption) -> RuleViolation {
        RuleViolation::NotRechargedYet {
            combatant_id: self.monster_id,
            action_option,
        }
    }

    fn apply_condition(&mut self, combatant_id: CombatantID, condition: Condition) {
        self.battle
            .submit_dungeon_master_command(DungeonMasterCommand::ApplyCondition {
                combatant_id,
                condition,
            })
            .unwrap();
    }
}

#[test]
fn a_special_action_affects_its_target_without_an_attack_roll() {
    let mut standoff: Standoff = Standoff::start(spitter(), cell(4, 0), &[FAILED_SAVE, 4, 5]);

    let events: Vec<BattleEvent> = standoff.spit().unwrap();

    assert_eq!(standoff.hero_hit_points(), 41);
    assert!(standoff.battle.active_turns()[0].has_used_action());
    for event in events {
        assert!(!matches!(event, BattleEvent::AttackRolled { .. }));
    }
}

#[test]
fn a_successful_saving_throw_against_a_special_action_halves_the_damage() {
    let mut standoff: Standoff = Standoff::start(spitter(), cell(4, 0), &[SUCCESSFUL_SAVE, 4, 5]);

    standoff.spit().unwrap();

    assert_eq!(standoff.hero_hit_points(), 46);
}

#[test]
fn a_special_action_needs_the_action_range_and_sight() {
    let mut too_far: Standoff = Standoff::start(spitter(), cell(7, 0), &[]);
    assert_eq!(
        too_far.spit(),
        Err(RuleViolation::TargetBeyondRange {
            target_id: too_far.hero_id,
            distance_in_feet: 35,
            range_in_feet: 30,
        })
    );

    let mut blinded: Standoff = Standoff::start(spitter(), cell(4, 0), &[]);
    blinded.apply_condition(blinded.monster_id, Condition::Blinded);
    assert_eq!(
        blinded.spit(),
        Err(RuleViolation::CannotSeeTarget {
            combatant_id: blinded.monster_id,
            target_id: blinded.hero_id,
        })
    );

    let mut charmed: Standoff = Standoff::start(spitter(), cell(4, 0), &[]);
    charmed.apply_condition(
        charmed.monster_id,
        Condition::Charmed {
            charmer_id: charmed.hero_id,
        },
    );
    assert_eq!(
        charmed.spit(),
        Err(RuleViolation::CharmedByTarget {
            combatant_id: charmed.monster_id,
            charmer_id: charmed.hero_id,
        })
    );

    let mut already_attacked: Standoff = Standoff::start(spitter(), cell(1, 0), &[2]);
    already_attacked.bite().unwrap();
    assert_eq!(
        already_attacked.spit(),
        Err(RuleViolation::ActionAlreadyUsed {
            combatant_id: already_attacked.monster_id
        })
    );
}

#[test]
fn an_unknown_special_action_is_rejected() {
    let mut standoff: Standoff =
        Standoff::start(StatBlockBuilder::new("Rat").hit_points(50), cell(4, 0), &[]);

    assert_eq!(
        standoff.spit(),
        Err(RuleViolation::UnknownSpecialAction {
            combatant_id: standoff.monster_id,
            special_action_index: 0,
        })
    );
}

#[test]
fn a_special_action_has_to_recharge_after_each_use() {
    let mut standoff: Standoff = Standoff::start(
        spitter(),
        cell(4, 0),
        &[FAILED_SAVE, 1, 1, 4, 5, FAILED_SAVE, 1, 1],
    );
    standoff.spit().unwrap();
    assert!(standoff.monster().has_expended(SPIT));

    let failed_recharge: Vec<BattleEvent> = standoff.play_round();
    assert!(failed_recharge.contains(&BattleEvent::RechargeRolled {
        combatant_id: standoff.monster_id,
        action_option: SPIT,
        recharge: Recharge { lowest_roll: 5 },
        die_result: 4,
        is_regained: false,
    }));
    assert_eq!(standoff.spit(), Err(standoff.not_recharged(SPIT)));

    standoff.play_round();
    assert!(!standoff.monster().has_expended(SPIT));
    assert!(standoff.spit().is_ok());
}

#[test]
fn a_recharge_is_rolled_only_after_a_use() {
    let mut standoff: Standoff = Standoff::start(spitter(), cell(4, 0), &[]);

    let events: Vec<BattleEvent> = standoff.play_round();

    for event in events {
        assert!(!matches!(event, BattleEvent::RechargeRolled { .. }));
    }
}

#[test]
fn a_creature_recharges_while_it_cannot_act() {
    let mut standoff: Standoff = Standoff::start(spitter(), cell(4, 0), &[FAILED_SAVE, 1, 1, 6]);
    standoff.spit().unwrap();
    standoff.apply_condition(standoff.monster_id, Condition::Stunned);

    standoff.play_round();

    assert!(!standoff.monster().has_expended(SPIT));
}

#[test]
fn an_attack_can_have_to_recharge_too() {
    let monster: StatBlockBuilder = StatBlockBuilder::new("Snapper")
        .hit_points(50)
        .attack_recharge(6);
    let mut standoff: Standoff = Standoff::start(monster, cell(1, 0), &[HIT, 4, 5, 6, HIT, 4]);

    standoff.bite().unwrap();
    standoff.play_round();
    assert_eq!(standoff.bite(), Err(standoff.not_recharged(BITE)));

    standoff.play_round();
    assert!(standoff.bite().is_ok());
}

#[test]
fn an_attack_that_has_not_recharged_cannot_be_readied_or_used_as_a_reaction() {
    let monster: StatBlockBuilder = StatBlockBuilder::new("Snapper")
        .hit_points(50)
        .attack_recharge(6);
    let mut standoff: Standoff = Standoff::start(monster, cell(1, 0), &[HIT, 4, 5]);
    standoff.bite().unwrap();

    standoff
        .battle
        .submit(Intent::EndTurn {
            combatant_id: standoff.monster_id,
        })
        .unwrap();
    standoff
        .battle
        .submit(Intent::Move {
            combatant_id: standoff.hero_id,
            waypoints: vec![cell(4, 0)],
        })
        .unwrap();
    assert!(standoff.battle.interrupted_move().is_none());

    standoff
        .battle
        .submit(Intent::EndTurn {
            combatant_id: standoff.hero_id,
        })
        .unwrap();
    let ready: Intent = Intent::Ready {
        combatant_id: standoff.monster_id,
        readied_action: ReadiedAction {
            trigger: String::from("the hero comes back"),
            response: ReadiedResponse::Attack { attack_index: 0 },
        },
    };
    assert_eq!(
        standoff.battle.submit(ready),
        Err(standoff.not_recharged(BITE))
    );
}

#[test]
fn a_replay_remembers_what_has_not_recharged() {
    let mut standoff: Standoff = Standoff::start(spitter(), cell(4, 0), &[FAILED_SAVE, 1, 1, 2]);
    standoff.spit().unwrap();
    standoff.play_round();

    let replayed_battle: Battle = Battle::replay(
        Edition::Srd52.create_ruleset(),
        Box::new(GridBattlefield::new(20, 20)),
        DiceRoller::preset(vec![]),
        standoff.battle.event_log(),
    );

    let replayed_monster: &Combatant = replayed_battle.combatant(standoff.monster_id).unwrap();
    assert_eq!(replayed_monster, standoff.monster());
    assert!(replayed_monster.has_expended(SPIT));
}

#[test]
fn a_recharge_reads_like_a_stat_block() {
    assert_eq!(Recharge { lowest_roll: 5 }.to_string(), "recharge 5-6");
    assert_eq!(Recharge { lowest_roll: 6 }.to_string(), "recharge 6");
}
