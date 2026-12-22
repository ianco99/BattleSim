use std::fs;
use std::path::{Path, PathBuf};

use content::monsters::{ChallengeRating, MonsterDefinition};
use content::{ContentError, ContentLibrary, ContentProblem};
use rules::actions::Recharge;
use rules::rulesets::Edition;

const CONTENT_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content");
const TEMPORARY_FOLDER: &str = env!("CARGO_TARGET_TMPDIR");

const RAT: &str = r#"{
    "id": "rat",
    "display_name": "Rat",
    "size": "tiny",
    "creature_type": "beast",
    "challenge_rating": "0",
    "armor_class": 10,
    "hit_points": { "average": 2, "dice": "1d4" },
    "speed_in_feet": 20,
    "ability_scores": {
        "strength": 2,
        "dexterity": 11,
        "constitution": 9,
        "intelligence": 2,
        "wisdom": 10,
        "charisma": 4
    },
    "attacks": [
        {
            "name": "Bite",
            "range": { "melee": { "reach_in_feet": 5 } },
            "attack_bonus": { "set": { "value": 0 } },
            "hit_effects": [{ "damage": { "dice": "1", "damage_type": "piercing" } }]
        }
    ]
}"#;

fn load_single_monster(
    test_name: &str,
    file_name: &str,
    text: &str,
) -> Result<ContentLibrary, ContentError> {
    let content_folder: PathBuf = Path::new(TEMPORARY_FOLDER).join(test_name);
    let monster_folder: PathBuf = content_folder.join("srd-5.1").join("monsters");
    fs::create_dir_all(&monster_folder).unwrap();
    fs::write(monster_folder.join(file_name), text).unwrap();
    ContentLibrary::load(Edition::Srd51, &content_folder)
}

fn problem_with(test_name: &str, text: &str) -> ContentProblem {
    match load_single_monster(test_name, "rat.json", text) {
        Err(ContentError::InvalidEntry { source, .. }) => source,
        other_result => panic!("expected an invalid entry, got {other_result:?}"),
    }
}

#[test]
fn each_edition_has_its_own_monsters() {
    let library_2014: ContentLibrary =
        ContentLibrary::load(Edition::Srd51, Path::new(CONTENT_FOLDER)).unwrap();
    let library_2024: ContentLibrary =
        ContentLibrary::load(Edition::Srd52, Path::new(CONTENT_FOLDER)).unwrap();

    assert_eq!(library_2014.edition(), Edition::Srd51);
    assert_eq!(library_2024.edition(), Edition::Srd52);
    assert!(library_2014.find_monster("orc").is_some());
    assert!(library_2024.find_monster("orc").is_none());
    assert_eq!(
        library_2014
            .find_monster("ogre")
            .unwrap()
            .hit_points
            .average,
        59
    );
    assert_eq!(
        library_2024
            .find_monster("ogre")
            .unwrap()
            .hit_points
            .average,
        68
    );
}

#[test]
fn a_new_file_is_a_new_monster() {
    let library: ContentLibrary = load_single_monster("new_file", "rat.json", RAT).unwrap();

    let rat: &MonsterDefinition = library.find_monster("rat").unwrap();
    assert_eq!(rat.display_name, "Rat");
    assert_eq!(rat.challenge_rating, ChallengeRating::Whole { rating: 0 });
}

#[test]
fn a_file_named_after_another_monster_is_rejected() {
    let result: Result<ContentLibrary, ContentError> =
        load_single_monster("wrong_name", "mouse.json", RAT);

    let error: ContentError = result.unwrap_err();
    assert!(error.to_string().contains("mouse.json"));
    assert!(error.to_string().contains("\"rat\""));
}

#[test]
fn a_misspelled_field_is_rejected() {
    let misspelled_text: String = RAT.replace("speed_in_feet", "sped_in_feet");

    let result: Result<ContentLibrary, ContentError> =
        load_single_monster("misspelled", "rat.json", &misspelled_text);

    let error: ContentError = result.unwrap_err();
    assert!(matches!(error, ContentError::InvalidJson { .. }));
    assert!(error.to_string().contains("sped_in_feet"));
}

#[test]
fn an_invalid_dice_expression_is_rejected() {
    let invalid_text: String = RAT.replace("1d4", "1x4");

    let result: Result<ContentLibrary, ContentError> =
        load_single_monster("invalid_dice", "rat.json", &invalid_text);

    assert!(result.unwrap_err().to_string().contains("1x4"));
}

#[test]
fn hit_points_that_do_not_match_their_dice_are_rejected() {
    let problem: ContentProblem = problem_with(
        "wrong_hit_points",
        &RAT.replace("\"average\": 2", "\"average\": 20"),
    );

    assert_eq!(
        problem,
        ContentProblem::HitPointAverageMismatch {
            dice: String::from("1d4"),
            dice_average: 2,
            written_average: 20,
        }
    );
}

#[test]
fn an_ability_score_above_thirty_is_rejected() {
    let problem: ContentProblem = problem_with(
        "wrong_ability_score",
        &RAT.replace("\"dexterity\": 11", "\"dexterity\": 110"),
    );

    assert!(matches!(
        problem,
        ContentProblem::AbilityScoreOutOfRange { score: 110, .. }
    ));
}

#[test]
fn an_attack_that_does_nothing_is_rejected() {
    let problem: ContentProblem = problem_with(
        "empty_attack",
        &RAT.replace(
            "[{ \"damage\": { \"dice\": \"1\", \"damage_type\": \"piercing\" } }]",
            "[]",
        ),
    );

    assert_eq!(
        problem,
        ContentProblem::AttackWithoutEffects {
            attack_name: String::from("Bite")
        }
    );
}

fn rat_with(additional_fields: &str) -> String {
    RAT.replace(
        "    \"attacks\": [",
        &format!("    {additional_fields},\n    \"attacks\": ["),
    )
}

#[test]
fn a_multiattack_can_only_use_the_attacks_of_the_monster_once_each() {
    let unknown: ContentProblem = problem_with(
        "unknown_multiattack",
        &rat_with("\"multiattack\": [{ \"attack_names\": [\"Bitte\"], \"count\": 2 }]"),
    );
    assert_eq!(
        unknown,
        ContentProblem::UnknownAttackInMultiattack {
            attack_name: String::from("Bitte")
        }
    );

    let repeated: ContentProblem = problem_with(
        "repeated_multiattack",
        &rat_with(
            "\"multiattack\": [{ \"attack_names\": [\"Bite\"], \"count\": 1 }, { \"attack_names\": [\"Bite\"], \"count\": 1 }]",
        ),
    );
    assert_eq!(
        repeated,
        ContentProblem::RepeatedAttackInMultiattack {
            attack_name: String::from("Bite")
        }
    );

    let empty: ContentProblem = problem_with(
        "empty_multiattack",
        &rat_with("\"multiattack\": [{ \"attack_names\": [\"Bite\"], \"count\": 0 }]"),
    );
    assert_eq!(empty, ContentProblem::EmptyMultiattackPart);
}

#[test]
fn two_attacks_with_the_same_name_are_rejected() {
    let bite: &str =
        &RAT[RAT.find("        {\n            \"name\"").unwrap()..RAT.rfind("\n    ]").unwrap()];
    let problem: ContentProblem = problem_with(
        "repeated_attack",
        &RAT.replace(bite, &format!("{bite},\n{bite}")),
    );

    assert_eq!(
        problem,
        ContentProblem::RepeatedAttackName {
            attack_name: String::from("Bite")
        }
    );
}

#[test]
fn a_recharge_that_always_or_never_works_is_rejected() {
    for lowest_roll in [1, 7] {
        let problem: ContentProblem = problem_with(
            &format!("recharge_{lowest_roll}"),
            &RAT.replace(
                "\"name\": \"Bite\",",
                &format!("\"name\": \"Bite\", \"recharge\": {{ \"lowest_roll\": {lowest_roll} }},"),
            ),
        );

        assert_eq!(
            problem,
            ContentProblem::ImpossibleRecharge {
                name: String::from("Bite"),
                recharge: Recharge { lowest_roll },
            }
        );
    }
}

#[test]
fn a_special_action_that_does_nothing_is_rejected() {
    let problem: ContentProblem = problem_with(
        "empty_special_action",
        &rat_with(
            "\"special_actions\": [{ \"name\": \"Squeak\", \"range_in_feet\": 30, \"effects\": [] }]",
        ),
    );

    assert_eq!(
        problem,
        ContentProblem::SpecialActionWithoutEffects {
            special_action_name: String::from("Squeak")
        }
    );
}

#[test]
fn an_unknown_trait_is_rejected() {
    let result: Result<ContentLibrary, ContentError> = load_single_monster(
        "unknown_trait",
        "rat.json",
        &rat_with("\"traits\": [\"pack_tacticts\"]"),
    );

    assert!(result.unwrap_err().to_string().contains("pack_tacticts"));
}

#[test]
fn a_missing_folder_is_reported_with_its_path() {
    let error: ContentError =
        ContentLibrary::load(Edition::Srd52, Path::new("no-such-folder")).unwrap_err();

    assert!(matches!(error, ContentError::Unreadable { .. }));
    assert!(error.to_string().contains("no-such-folder"));
}

#[test]
fn the_proficiency_bonus_grows_with_the_challenge_rating() {
    for (challenge_rating_text, expected_proficiency_bonus) in [
        ("1/8", 2),
        ("0", 2),
        ("4", 2),
        ("5", 3),
        ("8", 3),
        ("9", 4),
        ("17", 6),
        ("30", 9),
    ] {
        let challenge_rating: ChallengeRating =
            ChallengeRating::try_from(String::from(challenge_rating_text)).unwrap();
        assert_eq!(
            challenge_rating.proficiency_bonus(),
            expected_proficiency_bonus,
            "{challenge_rating_text}"
        );
    }
    assert!(ChallengeRating::try_from(String::from("1/3")).is_err());
}
