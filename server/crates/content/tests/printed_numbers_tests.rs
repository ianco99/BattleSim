use std::path::Path;

use content::ContentLibrary;
use content::monsters::MonsterDefinition;
use rules::battlefields::{GridBattlefield, Position};
use rules::combat::Battle;
use rules::combatants::{Combatant, CombatantID, SideID};
use rules::dice::DiceRoller;
use rules::effects::Effect;
use rules::rulesets::Edition;

const CONTENT_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content");

struct PrintedMonster {
    id: &'static str,
    armor_class: u32,
    hit_points: u32,
    initiative_bonus: i64,
    passive_perception: i64,
    attacks: &'static [(&'static str, i64, i64)],
}

const PRINTED_IN_SRD_51: [PrintedMonster; 13] = [
    PrintedMonster {
        id: "goblin",
        armor_class: 15,
        hit_points: 7,
        initiative_bonus: 2,
        passive_perception: 9,
        attacks: &[("Scimitar", 4, 5), ("Shortbow", 4, 5)],
    },
    PrintedMonster {
        id: "orc",
        armor_class: 13,
        hit_points: 15,
        initiative_bonus: 1,
        passive_perception: 10,
        attacks: &[
            ("Greataxe", 5, 9),
            ("Javelin", 5, 6),
            ("Javelin (thrown)", 5, 6),
        ],
    },
    PrintedMonster {
        id: "skeleton",
        armor_class: 13,
        hit_points: 13,
        initiative_bonus: 2,
        passive_perception: 9,
        attacks: &[("Shortsword", 4, 5), ("Shortbow", 4, 5)],
    },
    PrintedMonster {
        id: "zombie",
        armor_class: 8,
        hit_points: 22,
        initiative_bonus: -2,
        passive_perception: 8,
        attacks: &[("Slam", 3, 4)],
    },
    PrintedMonster {
        id: "wolf",
        armor_class: 13,
        hit_points: 11,
        initiative_bonus: 2,
        passive_perception: 13,
        attacks: &[("Bite", 4, 7)],
    },
    PrintedMonster {
        id: "ogre",
        armor_class: 11,
        hit_points: 59,
        initiative_bonus: -1,
        passive_perception: 8,
        attacks: &[
            ("Greatclub", 6, 13),
            ("Javelin", 6, 11),
            ("Javelin (thrown)", 6, 11),
        ],
    },
    PrintedMonster {
        id: "bandit",
        armor_class: 12,
        hit_points: 11,
        initiative_bonus: 1,
        passive_perception: 10,
        attacks: &[("Scimitar", 3, 4), ("Light Crossbow", 3, 5)],
    },
    PrintedMonster {
        id: "guard",
        armor_class: 16,
        hit_points: 11,
        initiative_bonus: 1,
        passive_perception: 12,
        attacks: &[
            ("Spear", 3, 4),
            ("Spear (two hands)", 3, 5),
            ("Spear (thrown)", 3, 4),
        ],
    },
    PrintedMonster {
        id: "giant-spider",
        armor_class: 14,
        hit_points: 26,
        initiative_bonus: 3,
        passive_perception: 10,
        attacks: &[("Bite", 5, 7), ("Web", 5, 0)],
    },
    PrintedMonster {
        id: "black-bear",
        armor_class: 11,
        hit_points: 19,
        initiative_bonus: 0,
        passive_perception: 13,
        attacks: &[("Bite", 4, 5), ("Claws", 4, 7)],
    },
    PrintedMonster {
        id: "ghoul",
        armor_class: 12,
        hit_points: 22,
        initiative_bonus: 2,
        passive_perception: 10,
        attacks: &[("Claws", 4, 7), ("Bite", 2, 9)],
    },
    PrintedMonster {
        id: "troll",
        armor_class: 15,
        hit_points: 84,
        initiative_bonus: 1,
        passive_perception: 12,
        attacks: &[("Bite", 7, 7), ("Claw", 7, 11)],
    },
    PrintedMonster {
        id: "adult-red-dragon",
        armor_class: 19,
        hit_points: 256,
        initiative_bonus: 0,
        passive_perception: 23,
        attacks: &[("Bite", 14, 19), ("Claw", 14, 15), ("Tail", 14, 17)],
    },
];

const PRINTED_IN_SRD_52: [PrintedMonster; 12] = [
    PrintedMonster {
        id: "goblin-warrior",
        armor_class: 15,
        hit_points: 10,
        initiative_bonus: 2,
        passive_perception: 9,
        attacks: &[("Scimitar", 4, 5), ("Shortbow", 4, 5)],
    },
    PrintedMonster {
        id: "skeleton",
        armor_class: 14,
        hit_points: 13,
        initiative_bonus: 3,
        passive_perception: 9,
        attacks: &[("Shortsword", 5, 6), ("Shortbow", 5, 6)],
    },
    PrintedMonster {
        id: "zombie",
        armor_class: 8,
        hit_points: 15,
        initiative_bonus: -2,
        passive_perception: 8,
        attacks: &[("Slam", 3, 5)],
    },
    PrintedMonster {
        id: "wolf",
        armor_class: 12,
        hit_points: 11,
        initiative_bonus: 2,
        passive_perception: 15,
        attacks: &[("Bite", 4, 5)],
    },
    PrintedMonster {
        id: "ogre",
        armor_class: 11,
        hit_points: 68,
        initiative_bonus: -1,
        passive_perception: 8,
        attacks: &[
            ("Greatclub", 6, 13),
            ("Javelin", 6, 11),
            ("Javelin (thrown)", 6, 11),
        ],
    },
    PrintedMonster {
        id: "bandit",
        armor_class: 12,
        hit_points: 11,
        initiative_bonus: 1,
        passive_perception: 10,
        attacks: &[("Scimitar", 3, 4), ("Light Crossbow", 3, 5)],
    },
    PrintedMonster {
        id: "guard",
        armor_class: 16,
        hit_points: 11,
        initiative_bonus: 1,
        passive_perception: 12,
        attacks: &[("Spear", 3, 4), ("Spear (thrown)", 3, 4)],
    },
    PrintedMonster {
        id: "giant-spider",
        armor_class: 14,
        hit_points: 26,
        initiative_bonus: 3,
        passive_perception: 14,
        attacks: &[("Bite", 5, 7)],
    },
    PrintedMonster {
        id: "black-bear",
        armor_class: 11,
        hit_points: 19,
        initiative_bonus: 1,
        passive_perception: 15,
        attacks: &[("Rend", 4, 5)],
    },
    PrintedMonster {
        id: "ghoul",
        armor_class: 12,
        hit_points: 22,
        initiative_bonus: 2,
        passive_perception: 10,
        attacks: &[("Claw", 4, 4), ("Bite", 4, 5)],
    },
    PrintedMonster {
        id: "troll",
        armor_class: 15,
        hit_points: 94,
        initiative_bonus: 1,
        passive_perception: 15,
        attacks: &[("Rend", 7, 11)],
    },
    PrintedMonster {
        id: "adult-red-dragon",
        armor_class: 19,
        hit_points: 256,
        initiative_bonus: 12,
        passive_perception: 23,
        attacks: &[("Rend", 14, 13)],
    },
];

fn assert_matches_the_printed_numbers(edition: Edition, printed_monsters: &[PrintedMonster]) {
    let library: ContentLibrary = ContentLibrary::load(edition, Path::new(CONTENT_FOLDER)).unwrap();
    for printed_monster in printed_monsters {
        let monster: &MonsterDefinition = library.find_monster(printed_monster.id).unwrap();
        let mut battle: Battle = Battle::new(
            edition.create_ruleset(),
            Box::new(GridBattlefield::new(5, 5)),
            DiceRoller::seeded(1),
        );
        let combatant_id: CombatantID = battle
            .add_combatant(
                SideID::new(0),
                monster.create_stat_block(&library),
                Position::new(0, 0),
            )
            .unwrap();
        let combatant: &Combatant = battle.combatant(combatant_id).unwrap();
        let name: &str = printed_monster.id;

        assert_eq!(
            combatant.armor_class(),
            printed_monster.armor_class,
            "{name}"
        );
        assert_eq!(
            combatant.hit_points().maximum(),
            printed_monster.hit_points,
            "{name}"
        );
        assert_eq!(
            combatant.initiative_bonus(),
            printed_monster.initiative_bonus,
            "{name}"
        );
        assert_eq!(
            combatant.passive_perception(battle.ruleset()),
            printed_monster.passive_perception,
            "{name}"
        );

        let mut attacks: Vec<(&str, i64, i64)> = Vec::new();
        for attack in &monster.attacks {
            let average_damage: i64 = match &attack.hit_effects[0] {
                Effect::Damage { dice, .. } => dice.average(),
                _ => 0,
            };
            attacks.push((
                &attack.name,
                combatant.attack_bonus_for(attack),
                average_damage,
            ));
        }
        assert_eq!(attacks, printed_monster.attacks, "{name}");
    }
}

#[test]
fn the_2014_monsters_have_the_numbers_printed_in_the_srd() {
    assert_matches_the_printed_numbers(Edition::Srd51, &PRINTED_IN_SRD_51);
}

#[test]
fn the_2024_monsters_have_the_numbers_printed_in_the_srd() {
    assert_matches_the_printed_numbers(Edition::Srd52, &PRINTED_IN_SRD_52);
}

fn describe_features(monster: &MonsterDefinition) -> String {
    let mut features: Vec<String> = Vec::new();
    for creature_trait in &monster.traits {
        features.push(creature_trait.to_string());
    }
    if !monster.multiattack.is_empty() {
        features.push(format!("Multiattack ({})", monster.multiattack));
    }
    for attack in &monster.attacks {
        if let Some(recharge) = attack.recharge {
            features.push(format!("{} attack ({recharge})", attack.name));
        }
    }
    for special_action in &monster.special_actions {
        let mut description: String = format!(
            "{} within {} ft",
            special_action.name, special_action.range_in_feet
        );
        if let Some(recharge) = special_action.recharge {
            description.push_str(&format!(" ({recharge})"));
        }
        features.push(description);
    }
    features.join(", ")
}

fn assert_has_the_printed_features(edition: Edition, printed_features: &[(&str, &str)]) {
    let library: ContentLibrary = ContentLibrary::load(edition, Path::new(CONTENT_FOLDER)).unwrap();
    for (monster_id, description) in printed_features {
        let monster: &MonsterDefinition = library.find_monster(monster_id).unwrap();
        assert_eq!(describe_features(monster), *description, "{monster_id}");
    }
}

#[test]
fn the_2014_monsters_have_the_features_printed_in_the_srd() {
    assert_has_the_printed_features(
        Edition::Srd51,
        &[
            ("black-bear", "Multiattack (Bite, Claws)"),
            ("giant-spider", "Web attack (recharge 5-6)"),
            ("orc", "Aggressive"),
            ("wolf", "Pack Tactics"),
            ("zombie", "Undead Fortitude"),
            ("troll", "Regeneration, Multiattack (Bite, Claw x2)"),
        ],
    );
}

#[test]
fn the_2024_monsters_have_the_features_printed_in_the_srd() {
    assert_has_the_printed_features(
        Edition::Srd52,
        &[
            ("black-bear", "Multiattack (Rend x2)"),
            ("ghoul", "Multiattack (Bite x2)"),
            ("giant-spider", "Web within 60 ft (recharge 5-6)"),
            ("wolf", "Pack Tactics"),
            ("zombie", "Undead Fortitude"),
            (
                "troll",
                "Regeneration, Multiattack (Rend x3), Charge within 0 ft",
            ),
        ],
    );
}
