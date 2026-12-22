use std::path::Path;

use content::ContentLibrary;
use content::monsters::MonsterDefinition;
use rules::attacks::DamageType;
use rules::battlefields::GridBattlefield;
use rules::combat::{Battle, BattleEvent, BattlePhase, DungeonMasterCommand, Intent};
use rules::combatants::{CombatantID, SideID};
use rules::dice::DiceRoller;
use rules::rulesets::Edition;
use tactics::AutomaticPlayer;

const CONTENT_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content");
const LAST_ROUND: u32 = 200;

struct Arena {
    library: ContentLibrary,
    battle: Battle,
}

impl Arena {
    fn open(edition: Edition, seed: u64) -> Arena {
        Arena {
            library: ContentLibrary::load(edition, Path::new(CONTENT_FOLDER)).unwrap(),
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
                monster.create_stat_block(),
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

#[test]
fn every_monster_can_fight_automatically_until_the_battle_ends() {
    for edition in Edition::ALL {
        let library: ContentLibrary =
            ContentLibrary::load(edition, Path::new(CONTENT_FOLDER)).unwrap();
        for monster in library.monsters() {
            let mut arena: Arena = Arena::open(edition, 7);
            arena.add(&monster.id, 0, 2, 2);
            arena.add(&monster.id, 0, 2, 6);
            arena.add(&monster.id, 1, 15, 2);
            arena.add(&monster.id, 1, 15, 6);
            arena.fight();
            assert!(
                matches!(arena.battle.phase(), BattlePhase::Ended { .. }),
                "{} still fights in round {}",
                monster.display_name,
                arena.battle.round()
            );
        }
    }
}

#[test]
fn an_automatic_combatant_finishes_off_the_wounded_enemy() {
    let mut arena: Arena = Arena::open(Edition::Srd51, 3);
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
