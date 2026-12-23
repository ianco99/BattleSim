use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::{self, Scope};

use content::ContentLibrary;
use content::monsters::MonsterDefinition;
use rules::attacks::DamageType;
use rules::battlefields::GridBattlefield;
use rules::combat::{Battle, BattleEvent, BattlePhase, DungeonMasterCommand, Intent};
use rules::combatants::{Ability, CombatantID, SideID, StatBlock};
use rules::dice::DiceRoller;
use rules::rulesets::Edition;
use rules::spells::{SpellSlots, Spellcasting};
use tactics::AutomaticPlayer;

const CONTENT_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content");
const LAST_ROUND: u32 = 200;

struct Arena<'library> {
    library: &'library ContentLibrary,
    battle: Battle,
}

impl<'library> Arena<'library> {
    fn load_library(edition: Edition) -> ContentLibrary {
        ContentLibrary::load(edition, Path::new(CONTENT_FOLDER)).unwrap()
    }

    fn open(library: &'library ContentLibrary, seed: u64) -> Arena<'library> {
        let edition: Edition = library.edition();
        Arena {
            library,
            battle: Battle::new(
                edition.create_ruleset(),
                Box::new(GridBattlefield::new(20, 20)),
                DiceRoller::seeded(seed),
            ),
        }
    }

    fn add(&mut self, monster_id: &str, side: u32, column: u32, row: u32) -> CombatantID {
        let monster: &MonsterDefinition = self.library.find_monster(monster_id).unwrap();
        self.battle
            .add_combatant(
                SideID::new(side),
                monster.create_stat_block(self.library),
                GridBattlefield::position_of_cell(column, row),
            )
            .unwrap()
    }

    fn fight(&mut self) {
        self.battle.start().unwrap();
        AutomaticPlayer::default()
            .play_until(&mut self.battle, LAST_ROUND)
            .unwrap();
    }
}

fn assert_can_fight_its_own_kind(library: &ContentLibrary, monster: &MonsterDefinition) {
    let mut arena: Arena = Arena::open(library, 7);
    arena.add(&monster.id, 0, 2, 2);
    arena.add(&monster.id, 0, 2, 8);
    arena.add(&monster.id, 1, 14, 2);
    arena.add(&monster.id, 1, 14, 8);
    arena.fight();
    assert!(
        matches!(arena.battle.phase(), BattlePhase::Ended { .. })
            || arena.battle.round() >= LAST_ROUND,
        "{} stops in round {}",
        monster.display_name,
        arena.battle.round()
    );
}

fn assert_every_monster_can_fight(edition: Edition) {
    let library: ContentLibrary = Arena::load_library(edition);
    let monsters: Vec<&MonsterDefinition> = library.monsters().collect();
    let next_monster: AtomicUsize = AtomicUsize::new(0);
    let thread_count: usize = thread::available_parallelism().unwrap().get();
    thread::scope(|scope: &Scope<'_, '_>| {
        for _ in 0..thread_count {
            scope.spawn(|| {
                while let Some(monster) = monsters.get(next_monster.fetch_add(1, Ordering::Relaxed))
                {
                    assert_can_fight_its_own_kind(&library, monster);
                }
            });
        }
    });
}

#[test]
fn every_2014_monster_can_fight_automatically() {
    assert_every_monster_can_fight(Edition::Srd51);
}

#[test]
fn every_2024_monster_can_fight_automatically() {
    assert_every_monster_can_fight(Edition::Srd52);
}

#[test]
fn an_automatic_combatant_finishes_off_the_wounded_enemy() {
    let library: ContentLibrary = Arena::load_library(Edition::Srd51);
    let mut arena: Arena = Arena::open(&library, 3);
    let ogre_id: CombatantID = arena.add("ogre", 0, 5, 5);
    arena.add("zombie", 1, 7, 5);
    let wounded_zombie_id: CombatantID = arena.add("zombie", 1, 5, 7);
    arena.battle.start().unwrap();
    arena
        .battle
        .submit_dungeon_master_command(DungeonMasterCommand::DealDamage {
            combatant_id: wounded_zombie_id,
            amount: 17,
            damage_type: DamageType::Fire,
        })
        .unwrap();
    while arena.battle.awaited_combatant_ids() != vec![ogre_id] {
        let combatant_id: CombatantID = arena.battle.awaited_combatant_ids()[0];
        arena
            .battle
            .submit(Intent::EndTurn { combatant_id })
            .unwrap();
    }

    let events: Vec<BattleEvent> = AutomaticPlayer::default()
        .act(&mut arena.battle, ogre_id)
        .unwrap();
    let mut attacked_ids: Vec<CombatantID> = Vec::new();
    for event in &events {
        if let BattleEvent::AttackRolled { target_id, .. } = event {
            attacked_ids.push(*target_id);
        }
    }
    assert_eq!(attacked_ids, vec![wounded_zombie_id]);
}

fn automatic_caster_of(library: &ContentLibrary, spell_id: &str) -> StatBlock {
    let mut stat_block: StatBlock = library
        .find_monster("mage")
        .unwrap()
        .create_stat_block(library);
    stat_block.maximum_hit_points = 300;
    stat_block.attacks.clear();
    stat_block.ability_scores.constitution = 30;
    stat_block.spellcasting = Some(Spellcasting {
        ability: Ability::Intelligence,
        caster_level: 9,
        spell_slots: SpellSlots::from_first_level(&[1, 1, 1, 1, 1]),
        spells: vec![library.find_spell(spell_id).unwrap().create_spell()],
        innate_castings: Vec::new(),
    });
    stat_block
}

fn events_of_automatic_caster(edition: Edition, spell_id: &str) -> Vec<BattleEvent> {
    let library: ContentLibrary = Arena::load_library(edition);
    let mut arena: Arena = Arena::open(&library, 5);
    arena
        .battle
        .add_combatant(
            SideID::new(0),
            automatic_caster_of(&library, spell_id),
            GridBattlefield::position_of_cell(2, 2),
        )
        .unwrap();
    arena.add("ogre", 1, 10, 2);
    arena.add("ogre", 1, 10, 6);
    arena.add("ogre", 1, 12, 8);
    arena.fight();
    arena.battle.event_log().to_vec()
}

#[test]
fn an_automatic_caster_uses_and_steers_lasting_areas() {
    for (edition, spell_id, does_steer) in [
        (Edition::Srd51, "flaming-sphere", true),
        (Edition::Srd52, "flaming-sphere", true),
        (Edition::Srd51, "wall-of-fire", false),
        (Edition::Srd52, "wall-of-fire", false),
        (Edition::Srd52, "cloudkill", false),
    ] {
        let events: Vec<BattleEvent> = events_of_automatic_caster(edition, spell_id);
        let has_area_appeared: bool = events
            .iter()
            .any(|event: &BattleEvent| matches!(event, BattleEvent::AreaAppeared { .. }));
        let has_steered: bool = events
            .iter()
            .any(|event: &BattleEvent| matches!(event, BattleEvent::AreaMoved { .. }));
        assert!(has_area_appeared, "{edition} {spell_id} is never cast");
        assert!(
            has_steered || !does_steer,
            "{edition} {spell_id} never moves"
        );
    }
}

#[test]
fn an_automatic_caster_uses_a_spell_again_instead_of_casting_it_anew() {
    for (edition, spell_id) in [
        (Edition::Srd51, "spiritual-weapon"),
        (Edition::Srd52, "spiritual-weapon"),
        (Edition::Srd51, "call-lightning"),
        (Edition::Srd52, "call-lightning"),
        (Edition::Srd51, "heat-metal"),
        (Edition::Srd52, "heat-metal"),
    ] {
        let events: Vec<BattleEvent> = events_of_automatic_caster(edition, spell_id);
        let cast_count: usize = events
            .iter()
            .filter(|event: &&BattleEvent| matches!(event, BattleEvent::SpellCast { .. }))
            .count();
        let repeat_count: usize = events
            .iter()
            .filter(|event: &&BattleEvent| matches!(event, BattleEvent::SpellRepeated { .. }))
            .count();
        assert!(cast_count > 0, "{edition} {spell_id} is never cast");
        assert!(
            repeat_count > 0,
            "{edition} {spell_id}: cast {cast_count} times, repeated {repeat_count} times"
        );
    }
}
