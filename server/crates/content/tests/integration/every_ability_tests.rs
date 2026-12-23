use std::path::Path;

use content::ContentLibrary;
use content::characters::{CharacterBuilder, CharacterChoices};
use rules::actions::{ActionAim, ActionTargeting, CastingTime, SpecialActionDefinition};
use rules::areas::ActiveArea;
use rules::battlefields::{AreaShape, GridBattlefield, Position};
use rules::combat::{Battle, BattleEvent, DungeonMasterCommand, Intent, RuleViolation, TurnSlot};
use rules::combatants::{
    Ability, AbilityScores, Combatant, CombatantID, CreatureSize, CreatureType, SideID, StatBlock,
};
use rules::dice::DiceRoller;
use rules::effects::EffectSource;
use rules::rulesets::Edition;
use rules::spells::{RepeatTargets, Spell, SpellRepeat, SpellSlots, Spellcasting};

const CONTENT_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content");
const GRID_SIDE: u32 = 60;
const HEROES: u32 = 1;
const MONSTERS: u32 = 2;
const ROUNDS_AFTER_THE_ACTION: u32 = 3;
const STURDY_HIT_POINTS: u32 = 2000;

struct Arena {
    edition: Edition,
    battle: Battle,
    user_id: CombatantID,
    humanoid_id: CombatantID,
    beast_id: CombatantID,
}

impl Arena {
    fn new(edition: Edition, library: &ContentLibrary, user: StatBlock, seed: u64) -> Arena {
        let mut battle: Battle = Battle::new(
            edition.create_ruleset(),
            Box::new(GridBattlefield::new(GRID_SIDE, GRID_SIDE)),
            DiceRoller::seeded(seed),
        );
        let humanoid: StatBlock = Arena::sturdy_creature(library, CreatureType::Humanoid);
        let beast: StatBlock = Arena::sturdy_creature(library, CreatureType::Beast);
        let user_id: CombatantID = battle
            .add_combatant(
                SideID::new(HEROES),
                user,
                GridBattlefield::position_of_cell(30, 30),
            )
            .expect("the middle is free");
        let humanoid_id: CombatantID = battle
            .add_combatant(
                SideID::new(MONSTERS),
                humanoid,
                GridBattlefield::position_of_cell(31, 30),
            )
            .expect("the space is free");
        let beast_id: CombatantID = battle
            .add_combatant(
                SideID::new(MONSTERS),
                beast,
                GridBattlefield::position_of_cell(31, 31),
            )
            .expect("the space is free");
        battle.start().expect("the battle starts");
        battle
            .submit_dungeon_master_command(DungeonMasterCommand::SetTurnOrder {
                turn_order: vec![
                    TurnSlot::single(user_id),
                    TurnSlot::single(humanoid_id),
                    TurnSlot::single(beast_id),
                ],
            })
            .expect("the turn order is complete");
        let mut arena: Arena = Arena {
            edition,
            battle,
            user_id,
            humanoid_id,
            beast_id,
        };
        arena.play_until_the_turn_of_the_user();
        arena
    }

    fn sturdy_creature(library: &ContentLibrary, creature_type: CreatureType) -> StatBlock {
        for monster in library.monsters() {
            let mut stat_block: StatBlock = monster.create_stat_block(library);
            if stat_block.creature_type == creature_type {
                stat_block.maximum_hit_points = STURDY_HIT_POINTS;
                stat_block.size = CreatureSize::Medium;
                return stat_block;
            }
        }
        panic!("there is no {creature_type:?}");
    }

    fn play_until_the_turn_of_the_user(&mut self) {
        while !self.is_turn_of_the_user() {
            self.finish_turn();
        }
    }

    fn is_turn_of_the_user(&self) -> bool {
        self.battle.active_turns()[0].combatant_id() == self.user_id
    }

    fn finish_turn(&mut self) {
        let combatant_id: CombatantID = self.battle.active_turns()[0].combatant_id();
        self.battle
            .submit(Intent::EndTurn { combatant_id })
            .expect("the turn can end");
    }

    fn aim_for(&self, targeting: ActionTargeting) -> ActionAim {
        let target_position: Position = self
            .battle
            .combatant(self.humanoid_id)
            .expect("the target is there")
            .position();
        match targeting {
            ActionTargeting::Oneself
            | ActionTargeting::Area {
                shape: AreaShape::Emanation { .. },
                ..
            } => ActionAim::Oneself,
            ActionTargeting::Space => ActionAim::Space {
                position: GridBattlefield::position_of_cell(30, 34),
            },
            ActionTargeting::Creatures {
                count,
                can_repeat_targets,
                creature_type,
                ..
            } => {
                let target_id: CombatantID = if creature_type == Some(CreatureType::Beast) {
                    self.beast_id
                } else {
                    self.humanoid_id
                };
                let target_count: u32 = if can_repeat_targets { count } else { 1 };
                let mut target_ids: Vec<CombatantID> = Vec::new();
                for _ in 0..target_count {
                    target_ids.push(target_id);
                }
                ActionAim::Creatures { target_ids }
            }
            ActionTargeting::Area {
                shape: AreaShape::Sphere { .. } | AreaShape::Square { .. },
                ..
            } => ActionAim::Point {
                center: target_position,
            },
            ActionTargeting::Area {
                shape: AreaShape::Wall { .. },
                ..
            } => ActionAim::Wall {
                start: target_position,
                toward: GridBattlefield::position_of_cell(40, 30),
            },
            ActionTargeting::Area { .. } => ActionAim::Direction {
                toward: target_position,
            },
        }
    }

    fn play_on(&mut self) {
        for _ in 0..ROUNDS_AFTER_THE_ACTION {
            if self.is_turn_of_the_user() {
                if !self.battle.active_turns()[0].has_used_action() {
                    self.move_areas_of_the_user();
                }
                self.attack_the_humanoid();
                self.finish_turn();
            }
            while !self.is_turn_of_the_user() {
                self.walk_away_and_back();
                self.finish_turn();
            }
        }
    }

    fn walk_away_and_back(&mut self) {
        let combatant_id: CombatantID = self.battle.active_turns()[0].combatant_id();
        let start: Position = self
            .battle
            .combatant(combatant_id)
            .expect("the walker is there")
            .position();
        for feet_down in [10, 0] {
            let _ = self.battle.submit(Intent::Move {
                combatant_id,
                waypoints: vec![Position::new(start.x_in_feet, start.y_in_feet + feet_down)],
            });
            while let Some(interrupted_move) = self.battle.interrupted_move() {
                let reactor_id: CombatantID = interrupted_move.offers()[0].reactor_id();
                self.battle
                    .submit(Intent::DeclineReaction {
                        combatant_id: reactor_id,
                    })
                    .expect("the reaction can be declined");
            }
            self.assert_areas_know_who_is_inside();
        }
    }

    fn move_areas_of_the_user(&mut self) {
        let active_areas: Vec<ActiveArea> = self.battle.active_areas().to_vec();
        for active_area in active_areas {
            if active_area.lasting_area().movement.is_none() {
                continue;
            }
            let aim: ActionAim = if active_area.shape().has_direction() {
                ActionAim::Direction {
                    toward: GridBattlefield::position_of_cell(30, 20),
                }
            } else {
                ActionAim::Point {
                    center: GridBattlefield::position_of_cell(32, 32),
                }
            };
            self.battle
                .submit(Intent::MoveArea {
                    combatant_id: self.user_id,
                    area_id: active_area.id(),
                    aim,
                })
                .unwrap_or_else(|problem: RuleViolation| {
                    panic!("{:?} could not move: {problem}", active_area.shape())
                });
            self.assert_areas_know_who_is_inside();
        }
    }

    fn assert_areas_know_who_is_inside(&self) {
        for active_area in self.battle.active_areas() {
            for combatant in self.battle.combatants() {
                assert_eq!(
                    active_area.has_occupant(combatant.id()),
                    active_area.is_covering(
                        combatant,
                        combatant.space(),
                        self.battle.battlefield()
                    ),
                    "combatant {} and {}",
                    combatant.id(),
                    active_area.shape()
                );
            }
        }
    }

    fn attack_the_humanoid(&mut self) {
        let has_attacks: bool = !self
            .battle
            .combatant(self.user_id)
            .expect("the user is there")
            .stat_block()
            .attacks
            .is_empty();
        if has_attacks {
            let _ = self.battle.submit(Intent::Attack {
                attacker_id: self.user_id,
                target_id: self.humanoid_id,
                attack_index: 0,
            });
        }
    }

    fn can_repeat_spell(&self) -> bool {
        self.battle
            .combatant(self.user_id)
            .expect("the user is there")
            .active_effects()
            .repeatable_spell_from(EffectSource::of_spell(self.user_id, 0))
            .is_some()
    }

    fn repeat_spell(&mut self, spell: &Spell, repeat: SpellRepeat, subject: &str) {
        let outcome: Result<Vec<BattleEvent>, RuleViolation> = self
            .battle
            .submit_dungeon_master_command(DungeonMasterCommand::ActFreely {
                intent: Intent::RepeatSpell {
                    caster_id: self.user_id,
                    spell_index: 0,
                    aim: self.aim_for(spell.targeting),
                },
            });
        if repeat.targets == RepeatTargets::NewOnceFallen {
            assert!(
                matches!(outcome, Err(RuleViolation::EarlierTargetStanding { .. })),
                "{subject}: {outcome:?}"
            );
        } else {
            assert!(outcome.is_ok(), "{subject}: {outcome:?}");
        }
    }

    fn assert_replays_from_json(&self, subject: &str) {
        let log_text: String =
            serde_json::to_string(self.battle.event_log()).expect("events can be saved");
        let saved_log: Vec<BattleEvent> =
            serde_json::from_str(&log_text).expect("saved events can be read");
        let replayed_battle: Battle = Battle::replay(
            self.edition.create_ruleset(),
            Box::new(GridBattlefield::new(GRID_SIDE, GRID_SIDE)),
            DiceRoller::seeded(0),
            &saved_log,
        );
        let mut combatants: Vec<&Combatant> = Vec::new();
        combatants.extend(self.battle.combatants());
        let mut replayed_combatants: Vec<&Combatant> = Vec::new();
        replayed_combatants.extend(replayed_battle.combatants());
        assert_eq!(combatants, replayed_combatants, "{subject}");
        assert_eq!(
            self.battle.active_turns(),
            replayed_battle.active_turns(),
            "{subject}"
        );
        assert_eq!(
            self.battle.active_areas(),
            replayed_battle.active_areas(),
            "{subject}"
        );
    }
}

struct Archmage;

impl Archmage {
    fn who_knows(library: &ContentLibrary, spells: Vec<Spell>) -> StatBlock {
        let mut stat_block: StatBlock = Arena::sturdy_creature(library, CreatureType::Humanoid);
        stat_block.name = String::from("Archmage");
        stat_block.spellcasting = Some(Spellcasting {
            innate_castings: Vec::new(),
            ability: Ability::Intelligence,
            caster_level: 1,
            spell_slots: SpellSlots::from_first_level(&[9; 9]),
            spells,
        });
        stat_block
    }
}

#[test]
fn every_spell_can_be_cast_and_replayed() {
    for edition in [Edition::Srd51, Edition::Srd52] {
        let library: ContentLibrary =
            ContentLibrary::load(edition, Path::new(CONTENT_FOLDER)).expect("the content loads");
        let mut repeated_count: u32 = 0;
        for (seed, definition) in (1..).zip(library.spells()) {
            let spell: Spell = definition.create_spell();
            let mut arena: Arena = Arena::new(
                edition,
                &library,
                Archmage::who_knows(&library, vec![spell.clone()]),
                seed,
            );
            let is_idle_at_first: bool = spell
                .repeat
                .is_some_and(|repeat: SpellRepeat| repeat.is_idle_when_cast);
            let intent: Intent = Intent::CastSpell {
                caster_id: arena.user_id,
                spell_index: 0,
                casting_level: spell.level,
                aim: if is_idle_at_first {
                    ActionAim::Oneself
                } else {
                    arena.aim_for(spell.targeting)
                },
            };
            let outcome: Result<Vec<BattleEvent>, RuleViolation> = arena.battle.submit(intent);
            let subject: String = format!("{edition} {}", spell.id);
            if spell.casting_time == CastingTime::LongerThanATurn {
                assert!(
                    matches!(outcome, Err(RuleViolation::TakesTooLongToCast { .. })),
                    "{subject}: {outcome:?}"
                );
                continue;
            }
            if spell.casting_time == CastingTime::Reaction && !spell.is_reaction_judged_by_hand() {
                continue;
            }
            assert!(outcome.is_ok(), "{subject}: {outcome:?}");
            if let Some(repeat) = spell.repeat
                && arena.can_repeat_spell()
            {
                arena.repeat_spell(&spell, repeat, &subject);
                repeated_count += 1;
            }
            arena.play_on();
            arena.assert_replays_from_json(&subject);
        }
        assert!(repeated_count >= 7, "only {repeated_count} spells repeated");
    }
}

#[test]
fn every_class_and_species_ability_can_be_used_and_replayed() {
    for edition in [Edition::Srd51, Edition::Srd52] {
        let library: ContentLibrary =
            ContentLibrary::load(edition, Path::new(CONTENT_FOLDER)).expect("the content loads");
        let mut used_count: u32 = 0;
        for (class, species) in library.classes().zip(library.species().cycle()) {
            for option_ids in option_sets(&library, &class.id, &species.id) {
                let choices: CharacterChoices =
                    high_level_choices(&class.id, &species.id, option_ids);
                let stat_block: StatBlock = CharacterBuilder::new(&library, &choices)
                    .expect("the ids exist")
                    .build()
                    .unwrap_or_else(|problem| panic!("{edition} {}: {problem}", class.id))
                    .stat_block;
                for special_action_index in 0..stat_block.special_actions.len() {
                    use_and_replay(edition, &library, &stat_block, special_action_index);
                    used_count += 1;
                }
            }
        }
        assert!(used_count > 100, "only {used_count} abilities were used");
    }
}

fn option_sets(library: &ContentLibrary, class_id: &str, species_id: &str) -> Vec<Vec<String>> {
    let mut sets: Vec<Vec<String>> = vec![Vec::new()];
    let class_features = &library
        .find_class(class_id)
        .expect("the class exists")
        .features;
    let species_features = &library
        .find_species(species_id)
        .expect("the species exists")
        .features;
    for feature in class_features.iter().chain(species_features) {
        if let Some(options) = &feature.options {
            for choice in &options.choices {
                sets.push(vec![choice.id.clone()]);
            }
        }
    }
    sets
}

fn high_level_choices(
    class_id: &str,
    species_id: &str,
    option_ids: Vec<String>,
) -> CharacterChoices {
    CharacterChoices {
        name: String::from("Veteran"),
        species_id: species_id.to_string(),
        class_id: class_id.to_string(),
        background_id: None,
        level: 20,
        base_ability_scores: AbilityScores {
            strength: 15,
            dexterity: 15,
            constitution: 15,
            intelligence: 15,
            wisdom: 15,
            charisma: 15,
        },
        ability_score_increases: Vec::new(),
        skills: Vec::new(),
        expert_skills: Vec::new(),
        option_ids,
        weapon_ids: vec![String::from("dagger")],
        mastered_weapon_ids: Vec::new(),
        armor_id: None,
        has_shield: false,
        spell_ids: Vec::new(),
        maximum_hit_points: Some(STURDY_HIT_POINTS),
    }
}

fn use_and_replay(
    edition: Edition,
    library: &ContentLibrary,
    stat_block: &StatBlock,
    special_action_index: usize,
) {
    let special_action: &SpecialActionDefinition =
        &stat_block.special_actions[special_action_index];
    let subject: String = format!("{edition} {}", special_action.name);
    let mut arena: Arena = Arena::new(edition, library, stat_block.clone(), 5);
    let intent: Intent = Intent::UseSpecialAction {
        combatant_id: arena.user_id,
        special_action_index,
        aim: arena.aim_for(special_action.targeting),
    };
    let outcome: Result<Vec<BattleEvent>, RuleViolation> = arena.battle.submit(intent);
    assert!(outcome.is_ok(), "{subject}: {outcome:?}");
    arena.play_on();
    arena.assert_replays_from_json(&subject);
}
