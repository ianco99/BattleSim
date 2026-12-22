mod fixtures;

use fixtures::{SpellBuilder, StatBlockBuilder};
use rules::actions::{ActionCost, ActionOption, BasicAction};
use rules::attacks::{AttackOutcome, DamageType};
use rules::battlefields::{GridBattlefield, Position, PositionError};
use rules::combat::{
    Battle, BattleEvent, DungeonMasterCommand, Intent, PlannedSpell, RuleViolation, TurnState,
};
use rules::combatants::{
    Ability, Combatant, CombatantID, CreatureTrait, CreatureType, LifeState, SideID, StatBlock,
};
use rules::conditions::Condition;
use rules::dice::{D20Roll, DiceExpression, DiceRoller};
use rules::effects::{Effect, EffectRequirement};
use rules::rulesets::Edition;
use rules::spells::{Spell, SpellAim, SpellRange, SpellSlots, Spellcasting};

const HIT: u32 = 15;
const MISS: u32 = 2;
const FAILED_SAVE: u32 = 3;
const SUCCESSFUL_SAVE: u32 = 18;
const CASTER_SIDE: u32 = 0;
const ENEMY_SIDE: u32 = 1;
const FIRST_SPELL: usize = 0;
const SECOND_SPELL: usize = 1;

fn cell(column: u32, row: u32) -> Position {
    GridBattlefield::position_of_cell(column, row)
}

fn caster_with(spells: Vec<Spell>, caster_level: u32) -> StatBlockBuilder {
    StatBlockBuilder::new("Caster")
        .hit_points(40)
        .wisdom(16)
        .spellcasting(Spellcasting {
            ability: Ability::Wisdom,
            caster_level,
            spell_slots: SpellSlots::from_first_level(&[4, 3, 2]),
            spells,
        })
}

struct Showdown {
    battle: Battle,
    caster_id: CombatantID,
    other_ids: Vec<CombatantID>,
}

impl Showdown {
    fn start(
        edition: Edition,
        caster: StatBlockBuilder,
        others: Vec<(u32, StatBlock, Position)>,
        dice: &[u32],
    ) -> Showdown {
        let mut die_results: Vec<u32> = vec![20];
        die_results.extend(vec![1; others.len()]);
        die_results.extend_from_slice(dice);
        let mut battle: Battle = Battle::new(
            edition.create_ruleset(),
            Box::new(GridBattlefield::new(40, 40)),
            DiceRoller::preset(die_results),
        );
        let caster_id: CombatantID = battle
            .add_combatant(SideID::new(CASTER_SIDE), caster.build(), cell(10, 10))
            .unwrap();
        let mut other_ids: Vec<CombatantID> = Vec::new();
        for (side, stat_block, position) in others {
            other_ids.push(
                battle
                    .add_combatant(SideID::new(side), stat_block, position)
                    .unwrap(),
            );
        }
        battle.start().unwrap();
        Showdown {
            battle,
            caster_id,
            other_ids,
        }
    }

    fn against_one(spell: Spell, distance_in_cells: u32, dice: &[u32]) -> Showdown {
        Showdown::start(
            Edition::Srd52,
            caster_with(vec![spell], 1),
            vec![(
                ENEMY_SIDE,
                sturdy("Enemy"),
                cell(10 + distance_in_cells, 10),
            )],
            dice,
        )
    }

    fn cast(
        &mut self,
        spell_index: usize,
        casting_level: u32,
        aim: SpellAim,
    ) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::CastSpell {
            caster_id: self.caster_id,
            spell_index,
            casting_level,
            aim,
        })
    }

    fn cast_on(
        &mut self,
        spell_index: usize,
        casting_level: u32,
        target_ids: &[CombatantID],
    ) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.cast(
            spell_index,
            casting_level,
            SpellAim::Creatures {
                target_ids: target_ids.to_vec(),
            },
        )
    }

    fn combatant(&self, combatant_id: CombatantID) -> &Combatant {
        self.battle.combatant(combatant_id).unwrap()
    }

    fn caster(&self) -> &Combatant {
        self.combatant(self.caster_id)
    }

    fn damage_taken_by(&self, combatant_id: CombatantID) -> u32 {
        let combatant: &Combatant = self.combatant(combatant_id);
        combatant.hit_points().maximum() - combatant.hit_points().current()
    }

    fn command(&mut self, command: DungeonMasterCommand) {
        self.battle.submit_dungeon_master_command(command).unwrap();
    }

    fn apply_condition(&mut self, combatant_id: CombatantID, condition: Condition) {
        self.command(DungeonMasterCommand::ApplyCondition {
            combatant_id,
            condition,
        });
    }

    fn deal_damage(&mut self, combatant_id: CombatantID, amount: u32) {
        self.command(DungeonMasterCommand::DealDamage {
            combatant_id,
            amount,
            damage_type: DamageType::Force,
        });
    }

    fn hide_caster(&mut self) {
        self.battle
            .submit(Intent::Hide {
                combatant_id: self.caster_id,
                action_cost: ActionCost::BonusAction,
            })
            .unwrap();
        assert!(self.caster().hiding_stealth_total().is_some());
    }
}

fn sturdy(name: &str) -> StatBlock {
    StatBlockBuilder::new(name).hit_points(60).build()
}

fn attack_rolls_in(events: &[BattleEvent]) -> Vec<(D20Roll, i64, AttackOutcome)> {
    let mut attack_rolls: Vec<(D20Roll, i64, AttackOutcome)> = Vec::new();
    for event in events {
        if let BattleEvent::AttackRolled {
            attack_roll,
            attack_bonus,
            outcome,
            action_option,
            ..
        } = event
        {
            assert_eq!(
                *action_option,
                ActionOption::Spell {
                    spell_index: FIRST_SPELL
                }
            );
            attack_rolls.push((*attack_roll, *attack_bonus, *outcome));
        }
    }
    attack_rolls
}

fn damage_amounts_in(events: &[BattleEvent]) -> Vec<(CombatantID, u32)> {
    let mut damage_amounts: Vec<(CombatantID, u32)> = Vec::new();
    for event in events {
        if let BattleEvent::DamageDealt {
            target_id, amount, ..
        } = event
        {
            damage_amounts.push((*target_id, *amount));
        }
    }
    damage_amounts
}

#[test]
fn a_cantrip_uses_the_action_but_no_spell_slot() {
    let mut showdown: Showdown =
        Showdown::against_one(SpellBuilder::fire_bolt().build(), 12, &[HIT, 7]);
    let enemy_id: CombatantID = showdown.other_ids[0];

    let events: Vec<BattleEvent> = showdown.cast_on(FIRST_SPELL, 0, &[enemy_id]).unwrap();

    assert_eq!(
        attack_rolls_in(&events),
        vec![(D20Roll::Normal { die_result: HIT }, 5, AttackOutcome::Hit)]
    );
    assert_eq!(showdown.damage_taken_by(enemy_id), 7);
    assert!(showdown.battle.active_turns()[0].has_used_action());
    assert_eq!(showdown.caster().spell_slots().count_at(1), 4);
    assert_eq!(
        showdown.cast_on(FIRST_SPELL, 0, &[enemy_id]),
        Err(RuleViolation::ActionAlreadyUsed {
            combatant_id: showdown.caster_id
        })
    );
}

#[test]
fn cantrips_grow_at_caster_levels_five_eleven_and_seventeen() {
    for (caster_level, expected_dice) in [
        (1, "1d10"),
        (4, "1d10"),
        (5, "2d10"),
        (10, "2d10"),
        (11, "3d10"),
        (16, "3d10"),
        (17, "4d10"),
        (20, "4d10"),
    ] {
        let effects: Vec<Effect> =
            SpellBuilder::fire_bolt()
                .build()
                .effects_when_cast(0, caster_level, 3);

        assert!(
            matches!(&effects[0], Effect::Damage { dice, .. } if dice.to_string() == expected_dice),
            "level {caster_level}: {effects:?}"
        );
    }
}

#[test]
fn a_spell_uses_a_slot_of_the_level_it_is_cast_at_and_grows_with_it() {
    let mut showdown: Showdown = Showdown::against_one(
        SpellBuilder::inflict_wounds().build(),
        1,
        &[HIT, 1, 2, 3, 4, 5],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];

    let events: Vec<BattleEvent> = showdown.cast_on(FIRST_SPELL, 3, &[enemy_id]).unwrap();

    assert_eq!(showdown.damage_taken_by(enemy_id), 15);
    assert!(events.contains(&BattleEvent::SpellSlotExpended {
        combatant_id: showdown.caster_id,
        slot_level: 3,
        remaining_count: 1,
    }));
    assert_eq!(showdown.caster().spell_slots().count_at(1), 4);
    assert_eq!(showdown.caster().spell_slots().count_at(3), 1);
}

#[test]
fn a_spell_needs_a_slot_of_its_own_level_or_higher() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        caster_with(
            vec![
                SpellBuilder::scorching_ray().build(),
                SpellBuilder::fire_bolt().build(),
            ],
            1,
        ),
        vec![(ENEMY_SIDE, sturdy("Enemy"), cell(12, 10))],
        &[],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    let event_count: usize = showdown.battle.event_log().len();

    for (spell_index, casting_level, spell_level) in [
        (FIRST_SPELL, 1, 2),
        (FIRST_SPELL, 10, 2),
        (SECOND_SPELL, 1, 0),
    ] {
        assert_eq!(
            showdown.cast_on(spell_index, casting_level, &[enemy_id; 3]),
            Err(RuleViolation::WrongCastingLevel {
                spell_level,
                casting_level,
            })
        );
    }
    assert_eq!(
        showdown.cast_on(FIRST_SPELL, 4, &[enemy_id; 5]),
        Err(RuleViolation::NoSpellSlotLeft {
            combatant_id: showdown.caster_id,
            slot_level: 4,
        })
    );
    assert_eq!(showdown.battle.event_log().len(), event_count);
}

#[test]
fn an_area_spell_rolls_its_damage_once_and_every_creature_saves_for_itself() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        caster_with(vec![SpellBuilder::fireball().build()], 5),
        vec![
            (ENEMY_SIDE, sturdy("Near"), cell(20, 10)),
            (ENEMY_SIDE, sturdy("Far"), cell(21, 11)),
            (CASTER_SIDE, sturdy("Friend"), cell(19, 9)),
            (ENEMY_SIDE, sturdy("Outside"), cell(25, 10)),
        ],
        &[6, 5, FAILED_SAVE, SUCCESSFUL_SAVE, FAILED_SAVE],
    );
    let ids: Vec<CombatantID> = showdown.other_ids.clone();

    let events: Vec<BattleEvent> = showdown
        .cast(
            FIRST_SPELL,
            3,
            SpellAim::Point {
                center: Position::new(100, 50),
            },
        )
        .unwrap();

    assert_eq!(
        damage_amounts_in(&events),
        vec![(ids[0], 11), (ids[1], 5), (ids[2], 11)]
    );
    assert_eq!(showdown.damage_taken_by(ids[3]), 0);
    for event in &events {
        if let BattleEvent::SavingThrowRolled { saving_throw, .. } = event {
            assert_eq!(saving_throw.difficulty_class, 13);
        }
    }
}

#[test]
fn a_caster_can_be_caught_in_their_own_sphere_but_not_in_their_own_cone() {
    let showdown: Showdown = Showdown::start(
        Edition::Srd52,
        caster_with(
            vec![
                SpellBuilder::fireball().build(),
                SpellBuilder::burning_cone().build(),
            ],
            5,
        ),
        vec![(ENEMY_SIDE, sturdy("Enemy"), cell(12, 10))],
        &[],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    let plan = |spell_index: usize, aim: SpellAim| -> Vec<CombatantID> {
        let planned_spell: PlannedSpell = showdown
            .battle
            .plan_spell(showdown.caster_id, spell_index, 3, &aim)
            .unwrap();
        planned_spell.target_ids
    };

    assert_eq!(
        plan(
            FIRST_SPELL,
            SpellAim::Point {
                center: cell(11, 10)
            }
        ),
        vec![showdown.caster_id, enemy_id]
    );
    assert_eq!(
        plan(
            SECOND_SPELL,
            SpellAim::Direction {
                toward: cell(12, 10)
            }
        ),
        vec![enemy_id]
    );
    assert!(
        plan(
            SECOND_SPELL,
            SpellAim::Direction {
                toward: cell(8, 10)
            }
        )
        .is_empty()
    );
}

#[test]
fn the_dead_are_left_out_of_an_area() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        caster_with(vec![SpellBuilder::fireball().build()], 5),
        vec![
            (ENEMY_SIDE, sturdy("Enemy"), cell(20, 10)),
            (ENEMY_SIDE, sturdy("Corpse"), cell(20, 11)),
        ],
        &[],
    );
    let corpse_id: CombatantID = showdown.other_ids[1];
    showdown.deal_damage(corpse_id, 60);

    let planned_spell: PlannedSpell = showdown
        .battle
        .plan_spell(
            showdown.caster_id,
            FIRST_SPELL,
            3,
            &SpellAim::Point {
                center: cell(20, 10),
            },
        )
        .unwrap();

    assert_eq!(planned_spell.target_ids, vec![showdown.other_ids[0]]);
}

#[test]
fn a_successful_save_against_a_cantrip_takes_no_damage() {
    let mut showdown: Showdown = Showdown::against_one(
        SpellBuilder::sacred_flame().build(),
        4,
        &[8, SUCCESSFUL_SAVE],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];

    let events: Vec<BattleEvent> = showdown.cast_on(FIRST_SPELL, 0, &[enemy_id]).unwrap();

    assert!(damage_amounts_in(&events).is_empty());
}

#[test]
fn magic_missile_darts_share_one_roll_in_2014_and_roll_apart_in_2024() {
    for (edition, dice, expected_amounts) in [
        (Edition::Srd51, vec![3], [8, 4]),
        (Edition::Srd52, vec![1, 2, 4], [5, 5]),
    ] {
        let mut showdown: Showdown = Showdown::start(
            edition,
            caster_with(vec![SpellBuilder::magic_missile().build()], 1),
            vec![
                (ENEMY_SIDE, sturdy("Twice"), cell(12, 10)),
                (ENEMY_SIDE, sturdy("Once"), cell(14, 10)),
            ],
            &dice,
        );
        let (twice_id, once_id): (CombatantID, CombatantID) =
            (showdown.other_ids[0], showdown.other_ids[1]);

        let events: Vec<BattleEvent> = showdown
            .cast_on(FIRST_SPELL, 1, &[twice_id, once_id, twice_id])
            .unwrap();

        assert_eq!(
            damage_amounts_in(&events),
            vec![
                (twice_id, expected_amounts[0]),
                (once_id, expected_amounts[1])
            ],
            "{edition}"
        );
    }
}

#[test]
fn a_higher_slot_adds_a_dart_and_every_dart_needs_a_target() {
    let mut showdown: Showdown =
        Showdown::against_one(SpellBuilder::magic_missile().build(), 2, &[1, 1, 1, 1]);
    let enemy_id: CombatantID = showdown.other_ids[0];

    assert_eq!(
        showdown.cast_on(FIRST_SPELL, 2, &[enemy_id; 3]),
        Err(RuleViolation::WrongTargetCount {
            expected_count: 4,
            given_count: 3,
        })
    );
    showdown.cast_on(FIRST_SPELL, 2, &[enemy_id; 4]).unwrap();

    assert_eq!(showdown.damage_taken_by(enemy_id), 8);
}

#[test]
fn darts_that_hit_together_ask_for_one_undead_fortitude_save() {
    let zombie: StatBlock = StatBlockBuilder::new("Zombie")
        .hit_points(6)
        .creature_trait(CreatureTrait::UndeadFortitude)
        .build();
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        caster_with(vec![SpellBuilder::magic_missile().build()], 1),
        vec![(ENEMY_SIDE, zombie, cell(12, 10))],
        &[4, 4, 4, 20],
    );
    let zombie_id: CombatantID = showdown.other_ids[0];

    showdown.cast_on(FIRST_SPELL, 1, &[zombie_id; 3]).unwrap();

    assert_eq!(showdown.combatant(zombie_id).hit_points().current(), 1);
}

#[test]
fn every_ray_is_its_own_attack() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        caster_with(vec![SpellBuilder::scorching_ray().build()], 3),
        vec![
            (ENEMY_SIDE, sturdy("First"), cell(14, 10)),
            (ENEMY_SIDE, sturdy("Second"), cell(14, 12)),
        ],
        &[HIT, 3, 4, MISS, 20, 1, 2, 3, 4],
    );
    let (first_id, second_id): (CombatantID, CombatantID) =
        (showdown.other_ids[0], showdown.other_ids[1]);

    let events: Vec<BattleEvent> = showdown
        .cast_on(FIRST_SPELL, 2, &[first_id, first_id, second_id])
        .unwrap();

    let mut outcomes: Vec<AttackOutcome> = Vec::new();
    for (_, _, outcome) in attack_rolls_in(&events) {
        outcomes.push(outcome);
    }
    assert_eq!(
        outcomes,
        vec![
            AttackOutcome::Hit,
            AttackOutcome::Miss,
            AttackOutcome::CriticalHit
        ]
    );
    assert_eq!(
        damage_amounts_in(&events),
        vec![(first_id, 7), (second_id, 10)]
    );
}

#[test]
fn rays_left_for_a_target_that_already_died_are_lost() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        caster_with(vec![SpellBuilder::scorching_ray().build()], 3),
        vec![
            (
                ENEMY_SIDE,
                StatBlockBuilder::new("Frail").hit_points(1).build(),
                cell(14, 10),
            ),
            (ENEMY_SIDE, sturdy("Second"), cell(14, 12)),
        ],
        &[HIT, 3, 4, MISS],
    );
    let (frail_id, second_id): (CombatantID, CombatantID) =
        (showdown.other_ids[0], showdown.other_ids[1]);

    let events: Vec<BattleEvent> = showdown
        .cast_on(FIRST_SPELL, 2, &[frail_id, frail_id, second_id])
        .unwrap();

    assert_eq!(attack_rolls_in(&events).len(), 2);
    assert_eq!(showdown.combatant(frail_id).life_state(), LifeState::Dead);
}

#[test]
fn a_healing_spell_adds_the_spellcasting_modifier_and_wakes_the_dying() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        caster_with(vec![SpellBuilder::healing_word().build()], 1),
        vec![
            (
                CASTER_SIDE,
                StatBlockBuilder::new("Friend")
                    .hit_points(20)
                    .makes_death_saving_throws()
                    .build(),
                cell(20, 10),
            ),
            (ENEMY_SIDE, sturdy("Enemy"), cell(30, 10)),
        ],
        &[2, 3],
    );
    let friend_id: CombatantID = showdown.other_ids[0];
    showdown.deal_damage(friend_id, 25);
    assert!(showdown.combatant(friend_id).is_down());

    showdown.cast_on(FIRST_SPELL, 2, &[friend_id]).unwrap();

    let friend: &Combatant = showdown.combatant(friend_id);
    assert_eq!(friend.hit_points().current(), 8);
    assert_eq!(friend.life_state(), LifeState::Alive);
    assert!(!friend.conditions().has(Condition::Unconscious));
    let active_turn: &TurnState = &showdown.battle.active_turns()[0];
    assert!(active_turn.has_used_bonus_action());
    assert!(!active_turn.has_used_action());
}

#[test]
fn healing_that_does_nothing_for_the_undead_still_spends_the_slot() {
    let healing_word: Spell = SpellBuilder::healing_word()
        .effects(vec![Effect::OnlyIf {
            requirement: EffectRequirement::TargetIsNot {
                creature_type: CreatureType::Undead,
            },
            effects: vec![Effect::Heal {
                dice: DiceExpression::parse("1d4").unwrap(),
            }],
        }])
        .build();
    let undead: StatBlock = StatBlockBuilder::new("Ghoul")
        .hit_points(20)
        .creature_type(CreatureType::Undead)
        .build();
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd51,
        caster_with(vec![healing_word], 1),
        vec![
            (ENEMY_SIDE, undead, cell(12, 10)),
            (CASTER_SIDE, sturdy("Friend"), cell(10, 12)),
        ],
        &[2],
    );
    let (undead_id, friend_id): (CombatantID, CombatantID) =
        (showdown.other_ids[0], showdown.other_ids[1]);
    showdown.deal_damage(undead_id, 10);
    showdown.deal_damage(friend_id, 10);

    showdown.cast_on(FIRST_SPELL, 1, &[undead_id]).unwrap();
    assert_eq!(showdown.damage_taken_by(undead_id), 10);
    assert_eq!(showdown.caster().spell_slots().count_at(1), 3);

    for combatant_id in [showdown.caster_id, undead_id, friend_id] {
        showdown
            .battle
            .submit(Intent::EndTurn { combatant_id })
            .unwrap();
    }
    showdown.cast_on(FIRST_SPELL, 1, &[friend_id]).unwrap();
    assert_eq!(showdown.damage_taken_by(friend_id), 5);
}

#[test]
fn each_edition_limits_spells_in_one_turn_its_own_way() {
    let cantrip: Spell = SpellBuilder::sacred_flame().build();
    let bonus_action_cantrip: Spell = SpellBuilder::sacred_flame()
        .casting_time(ActionCost::BonusAction)
        .build();
    let slot_spell: Spell = SpellBuilder::magic_missile().build();
    let bonus_action_slot_spell: Spell = SpellBuilder::healing_word().build();

    for (first_spell, second_spell, is_allowed_in_2014, is_allowed_in_2024) in [
        (&bonus_action_slot_spell, &cantrip, true, true),
        (&cantrip, &bonus_action_slot_spell, true, true),
        (&bonus_action_slot_spell, &slot_spell, false, false),
        (&slot_spell, &bonus_action_slot_spell, false, false),
        (&bonus_action_cantrip, &slot_spell, false, true),
        (&slot_spell, &bonus_action_cantrip, false, true),
    ] {
        for (edition, is_allowed) in [
            (Edition::Srd51, is_allowed_in_2014),
            (Edition::Srd52, is_allowed_in_2024),
        ] {
            let mut showdown: Showdown = Showdown::start(
                edition,
                caster_with(vec![first_spell.clone(), second_spell.clone()], 1),
                vec![(ENEMY_SIDE, sturdy("Enemy"), cell(12, 10))],
                &[1; 10],
            );
            let enemy_id: CombatantID = showdown.other_ids[0];
            for (spell_index, spell) in [(FIRST_SPELL, first_spell), (SECOND_SPELL, second_spell)] {
                let target_ids: Vec<CombatantID> = if spell.name == "Magic Missile" {
                    vec![enemy_id; 3]
                } else {
                    vec![enemy_id]
                };
                let result: Result<Vec<BattleEvent>, RuleViolation> =
                    showdown.cast_on(spell_index, spell.level, &target_ids);

                if spell_index == FIRST_SPELL || is_allowed {
                    assert!(result.is_ok(), "{edition}: {result:?}");
                } else {
                    assert_eq!(
                        result,
                        Err(RuleViolation::SpellNotAllowedThisTurn {
                            combatant_id: showdown.caster_id,
                            spell_index,
                        }),
                        "{edition}: {} then {}",
                        first_spell.name,
                        second_spell.name
                    );
                }
            }
        }
    }
}

#[test]
fn the_limit_on_spells_is_gone_on_the_next_turn() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd51,
        caster_with(
            vec![
                SpellBuilder::healing_word().build(),
                SpellBuilder::magic_missile().build(),
            ],
            1,
        ),
        vec![(ENEMY_SIDE, sturdy("Enemy"), cell(12, 10))],
        &[1; 4],
    );
    let (caster_id, enemy_id): (CombatantID, CombatantID) =
        (showdown.caster_id, showdown.other_ids[0]);
    showdown.cast_on(FIRST_SPELL, 1, &[caster_id]).unwrap();
    for combatant_id in [caster_id, enemy_id] {
        showdown
            .battle
            .submit(Intent::EndTurn { combatant_id })
            .unwrap();
    }

    assert!(showdown.cast_on(SECOND_SPELL, 1, &[enemy_id; 3]).is_ok());
}

#[test]
fn a_spell_only_needs_sight_when_it_says_so() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        caster_with(
            vec![
                SpellBuilder::fire_bolt().build(),
                SpellBuilder::sacred_flame().build(),
            ],
            1,
        ),
        vec![(ENEMY_SIDE, sturdy("Enemy"), cell(14, 10))],
        &[HIT, HIT, 5],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.apply_condition(enemy_id, Condition::Invisible);

    assert_eq!(
        showdown.cast_on(SECOND_SPELL, 0, &[enemy_id]),
        Err(RuleViolation::CannotSeeTarget {
            combatant_id: showdown.caster_id,
            target_id: enemy_id,
        })
    );
    let events: Vec<BattleEvent> = showdown.cast_on(FIRST_SPELL, 0, &[enemy_id]).unwrap();
    assert!(matches!(
        attack_rolls_in(&events)[0].0,
        D20Roll::Disadvantage { .. }
    ));
}

#[test]
fn a_target_has_to_be_within_range() {
    let mut touch: Showdown = Showdown::against_one(SpellBuilder::inflict_wounds().build(), 2, &[]);
    let enemy_id: CombatantID = touch.other_ids[0];
    assert_eq!(
        touch.cast_on(FIRST_SPELL, 1, &[enemy_id]),
        Err(RuleViolation::TargetBeyondRange {
            target_id: enemy_id,
            distance_in_feet: 10,
            range_in_feet: 5,
        })
    );

    let mut ranged: Showdown = Showdown::against_one(SpellBuilder::sacred_flame().build(), 13, &[]);
    let enemy_id: CombatantID = ranged.other_ids[0];
    assert_eq!(
        ranged.cast_on(FIRST_SPELL, 0, &[enemy_id]),
        Err(RuleViolation::TargetBeyondRange {
            target_id: enemy_id,
            distance_in_feet: 65,
            range_in_feet: 60,
        })
    );
}

#[test]
fn an_area_needs_the_right_kind_of_aim() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        caster_with(
            vec![
                SpellBuilder::fireball().build(),
                SpellBuilder::burning_cone().build(),
            ],
            5,
        ),
        vec![(ENEMY_SIDE, sturdy("Enemy"), cell(12, 10))],
        &[],
    );
    let (caster_id, enemy_id): (CombatantID, CombatantID) =
        (showdown.caster_id, showdown.other_ids[0]);
    let event_count: usize = showdown.battle.event_log().len();

    for (spell_index, aim) in [
        (
            FIRST_SPELL,
            SpellAim::Direction {
                toward: cell(12, 10),
            },
        ),
        (
            SECOND_SPELL,
            SpellAim::Point {
                center: cell(12, 10),
            },
        ),
        (
            FIRST_SPELL,
            SpellAim::Creatures {
                target_ids: vec![enemy_id],
            },
        ),
    ] {
        assert_eq!(
            showdown.cast(spell_index, 3, aim),
            Err(RuleViolation::WrongSpellAim {
                combatant_id: caster_id,
                spell_index,
            })
        );
    }
    assert_eq!(
        showdown.cast(
            SECOND_SPELL,
            3,
            SpellAim::Direction {
                toward: cell(10, 10)
            }
        ),
        Err(RuleViolation::AimedAtOwnSpace {
            combatant_id: caster_id
        })
    );
    assert_eq!(
        showdown.cast(
            FIRST_SPELL,
            3,
            SpellAim::Point {
                center: Position::new(12, 10)
            }
        ),
        Err(RuleViolation::InvalidPosition(PositionError::NotOnGrid {
            position: Position::new(12, 10)
        }))
    );
    assert_eq!(showdown.battle.event_log().len(), event_count);
}

#[test]
fn the_center_of_a_sphere_has_to_be_within_range() {
    let short_fireball: Spell = Spell {
        range: SpellRange::Distance { in_feet: 50 },
        ..SpellBuilder::fireball().build()
    };
    let showdown: Showdown = Showdown::against_one(short_fireball, 12, &[]);
    let plan = |x_in_feet: u32| -> Result<PlannedSpell, RuleViolation> {
        showdown.battle.plan_spell(
            showdown.caster_id,
            FIRST_SPELL,
            3,
            &SpellAim::Point {
                center: Position::new(x_in_feet, 50),
            },
        )
    };

    assert!(plan(105).is_ok());
    assert!(plan(0).is_ok());
    assert_eq!(
        plan(110),
        Err(RuleViolation::PointBeyondRange {
            point: Position::new(110, 50),
            distance_in_feet: 55,
            range_in_feet: 50,
        })
    );
}

#[test]
fn an_enemy_nearby_hinders_ranged_spell_attacks_but_not_melee_ones() {
    for (spell, casting_level, dice, is_hindered) in [
        (
            SpellBuilder::fire_bolt().build(),
            0,
            vec![HIT, HIT, 1],
            true,
        ),
        (
            SpellBuilder::inflict_wounds().build(),
            1,
            vec![HIT, 1, 1, 1],
            false,
        ),
    ] {
        let mut showdown: Showdown = Showdown::against_one(spell, 1, &dice);
        let enemy_id: CombatantID = showdown.other_ids[0];

        let events: Vec<BattleEvent> = showdown
            .cast_on(FIRST_SPELL, casting_level, &[enemy_id])
            .unwrap();

        assert_eq!(
            matches!(attack_rolls_in(&events)[0].0, D20Roll::Disadvantage { .. }),
            is_hindered
        );
    }
}

#[test]
fn a_hidden_caster_has_advantage_on_the_first_attack_only() {
    let caster: StatBlockBuilder = caster_with(vec![SpellBuilder::scorching_ray().build()], 3)
        .bonus_action_option(BasicAction::Hide);
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        caster,
        vec![(ENEMY_SIDE, sturdy("Enemy"), cell(14, 10))],
        &[20, MISS, MISS, MISS, MISS],
    );
    let enemy_id: CombatantID = showdown.other_ids[0];
    showdown.hide_caster();

    let events: Vec<BattleEvent> = showdown.cast_on(FIRST_SPELL, 2, &[enemy_id; 3]).unwrap();

    let attack_rolls: Vec<(D20Roll, i64, AttackOutcome)> = attack_rolls_in(&events);
    assert!(matches!(attack_rolls[0].0, D20Roll::Advantage { .. }));
    assert!(matches!(attack_rolls[1].0, D20Roll::Normal { .. }));
    assert!(showdown.caster().hiding_stealth_total().is_none());
}

#[test]
fn speaking_a_spell_gives_a_hidden_caster_away() {
    for edition in Edition::ALL {
        for (spell, is_given_away) in [
            (SpellBuilder::sacred_flame().build(), true),
            (SpellBuilder::sacred_flame().silent().build(), false),
        ] {
            let caster: StatBlockBuilder =
                caster_with(vec![spell], 1).bonus_action_option(BasicAction::Hide);
            let mut showdown: Showdown = Showdown::start(
                edition,
                caster,
                vec![(ENEMY_SIDE, sturdy("Enemy"), cell(14, 10))],
                &[20, 4, FAILED_SAVE],
            );
            let enemy_id: CombatantID = showdown.other_ids[0];
            showdown.hide_caster();

            showdown.cast_on(FIRST_SPELL, 0, &[enemy_id]).unwrap();

            assert_eq!(
                showdown.caster().hiding_stealth_total().is_none(),
                is_given_away,
                "{edition}"
            );
        }
    }
}

#[test]
fn a_charmed_caster_can_heal_the_charmer_but_not_harm_them() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        caster_with(
            vec![
                SpellBuilder::magic_missile().build(),
                SpellBuilder::healing_word().build(),
            ],
            1,
        ),
        vec![(ENEMY_SIDE, sturdy("Charmer"), cell(12, 10))],
        &[1],
    );
    let (caster_id, charmer_id): (CombatantID, CombatantID) =
        (showdown.caster_id, showdown.other_ids[0]);
    showdown.apply_condition(caster_id, Condition::Charmed { charmer_id });

    assert_eq!(
        showdown.cast_on(FIRST_SPELL, 1, &[charmer_id; 3]),
        Err(RuleViolation::CharmedByTarget {
            combatant_id: caster_id,
            charmer_id,
        })
    );
    assert!(showdown.cast_on(SECOND_SPELL, 1, &[charmer_id]).is_ok());
}

#[test]
fn the_dead_cannot_be_healed_by_a_spell() {
    let mut showdown: Showdown = Showdown::start(
        Edition::Srd52,
        caster_with(vec![SpellBuilder::healing_word().build()], 1),
        vec![
            (CASTER_SIDE, sturdy("Friend"), cell(10, 12)),
            (ENEMY_SIDE, sturdy("Enemy"), cell(20, 10)),
        ],
        &[],
    );
    let friend_id: CombatantID = showdown.other_ids[0];
    showdown.deal_damage(friend_id, 60);

    assert_eq!(
        showdown.cast_on(FIRST_SPELL, 1, &[friend_id]),
        Err(RuleViolation::TargetIsDead {
            target_id: friend_id
        })
    );
}

#[test]
fn only_a_caster_on_their_turn_can_cast_a_spell_they_know() {
    let mut showdown: Showdown = Showdown::against_one(SpellBuilder::fire_bolt().build(), 4, &[]);
    let (caster_id, enemy_id): (CombatantID, CombatantID) =
        (showdown.caster_id, showdown.other_ids[0]);

    assert_eq!(
        showdown.cast_on(SECOND_SPELL, 0, &[enemy_id]),
        Err(RuleViolation::UnknownSpell {
            combatant_id: caster_id,
            spell_index: SECOND_SPELL,
        })
    );
    showdown.apply_condition(caster_id, Condition::Incapacitated);
    assert_eq!(
        showdown.cast_on(FIRST_SPELL, 0, &[enemy_id]),
        Err(RuleViolation::Incapacitated {
            combatant_id: caster_id
        })
    );
    showdown
        .battle
        .submit(Intent::EndTurn {
            combatant_id: caster_id,
        })
        .unwrap();
    assert_eq!(
        showdown.cast_on(FIRST_SPELL, 0, &[enemy_id]),
        Err(RuleViolation::NotThisCombatantsTurn {
            combatant_id: caster_id
        })
    );
    showdown.caster_id = enemy_id;
    assert_eq!(
        showdown.cast_on(FIRST_SPELL, 0, &[caster_id]),
        Err(RuleViolation::UnknownSpell {
            combatant_id: enemy_id,
            spell_index: FIRST_SPELL,
        })
    );
}

#[test]
fn exhaustion_lowers_spell_attacks_but_not_the_difficulty_class_in_2024() {
    let mut showdown: Showdown = Showdown::against_one(SpellBuilder::fire_bolt().build(), 4, &[]);
    let (caster_id, enemy_id): (CombatantID, CombatantID) =
        (showdown.caster_id, showdown.other_ids[0]);
    showdown.command(DungeonMasterCommand::SetExhaustionLevel {
        combatant_id: caster_id,
        exhaustion_level: 2,
    });

    let planned_spell: PlannedSpell = showdown
        .battle
        .plan_spell(
            caster_id,
            FIRST_SPELL,
            0,
            &SpellAim::Creatures {
                target_ids: vec![enemy_id],
            },
        )
        .unwrap();

    assert_eq!(planned_spell.attack_bonus, 1);
    assert_eq!(planned_spell.difficulty_class, 13);
}

#[test]
fn replaying_the_log_restores_spell_slots_and_the_spells_of_the_turn() {
    let mut showdown: Showdown =
        Showdown::against_one(SpellBuilder::healing_word().build(), 4, &[1, 1]);
    let caster_id: CombatantID = showdown.caster_id;
    showdown.cast_on(FIRST_SPELL, 2, &[caster_id]).unwrap();

    let replayed_battle: Battle = Battle::replay(
        Edition::Srd52.create_ruleset(),
        Box::new(GridBattlefield::new(40, 40)),
        DiceRoller::preset(Vec::new()),
        showdown.battle.event_log(),
    );

    assert_eq!(
        replayed_battle.combatant(caster_id),
        showdown.battle.combatant(caster_id)
    );
    assert_eq!(
        replayed_battle.active_turns(),
        showdown.battle.active_turns()
    );
    assert_eq!(replayed_battle.active_turns()[0].spells_cast().len(), 1);
}
