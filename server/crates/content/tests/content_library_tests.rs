use std::fs;
use std::path::{Path, PathBuf};

use content::monsters::{ChallengeRating, MonsterDefinition};
use content::spells::SpellDefinition;
use content::{ContentError, ContentLibrary, ContentProblem};
use rules::actions::Recharge;
use rules::rulesets::Edition;
use rules::spells::SpellRange;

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

fn load_single_entry(
    test_name: &str,
    folder: &str,
    file_name: &str,
    text: &str,
) -> Result<ContentLibrary, ContentError> {
    let content_folder: PathBuf = Path::new(TEMPORARY_FOLDER).join(test_name);
    let edition_folder: PathBuf = content_folder.join("srd-5.1");
    for entry_folder in [
        "monsters",
        "spells",
        "species",
        "classes",
        "backgrounds",
        "weapons",
        "armors",
    ] {
        fs::create_dir_all(edition_folder.join(entry_folder)).unwrap();
    }
    fs::write(edition_folder.join(folder).join(file_name), text).unwrap();
    ContentLibrary::load(Edition::Srd51, &content_folder)
}

fn load_single_monster(
    test_name: &str,
    file_name: &str,
    text: &str,
) -> Result<ContentLibrary, ContentError> {
    load_single_entry(test_name, "monsters", file_name, text)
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

const SPARK: &str = r#"{
    "id": "spark",
    "display_name": "Spark",
    "level": 1,
    "school": "evocation",
    "casting_time": "action",
    "components": { "is_verbal": true, "is_somatic": false },
    "range": "touch",
    "targeting": { "creatures": { "count": 1, "is_sight_required": false } },
    "resolution": "automatic",
    "effects": [{ "damage": { "dice": "1d4", "damage_type": "lightning" } }]
}"#;

fn problem_with_spell(test_name: &str, text: &str) -> ContentProblem {
    match load_single_entry(test_name, "spells", "spark.json", text) {
        Err(ContentError::InvalidEntry { source, .. }) => source,
        other_result => panic!("expected an invalid entry, got {other_result:?}"),
    }
}

#[test]
fn a_new_file_is_a_new_spell() {
    let library: ContentLibrary =
        load_single_entry("new_spell", "spells", "spark.json", SPARK).unwrap();

    let spark: &SpellDefinition = library.find_spell("spark").unwrap();
    assert_eq!(spark.create_spell().name, "Spark");
    assert_eq!(library.spells().len(), 1);
}

#[test]
fn a_spell_that_cannot_work_is_rejected() {
    for (test_name, text, expected_problem) in [
        (
            "spell_level",
            SPARK.replace("\"level\": 1", "\"level\": 10"),
            ContentProblem::SpellLevelTooHigh { level: 10 },
        ),
        (
            "spell_effects",
            SPARK.replace(
                "[{ \"damage\": { \"dice\": \"1d4\", \"damage_type\": \"lightning\" } }]",
                "[]",
            ),
            ContentProblem::SpellWithoutEffects,
        ),
        (
            "spell_targets",
            SPARK.replace("\"count\": 1", "\"count\": 0"),
            ContentProblem::SpellWithoutTargets,
        ),
        (
            "spell_self_range",
            SPARK.replace("\"touch\"", "\"self\""),
            ContentProblem::SpellRangeDoesNotFitItsTargets {
                range: SpellRange::Caster,
            },
        ),
        (
            "spell_cone_range",
            SPARK.replace(
                "{ \"creatures\": { \"count\": 1, \"is_sight_required\": false } }",
                "{ \"area\": { \"shape\": { \"cone\": { \"length_in_feet\": 15 } } } }",
            ),
            ContentProblem::SpellRangeDoesNotFitItsTargets {
                range: SpellRange::Touch,
            },
        ),
    ] {
        assert_eq!(problem_with_spell(test_name, &text), expected_problem);
    }
}

#[test]
fn a_spell_file_cannot_hold_damage_that_was_already_rolled() {
    let problem: ContentProblem = problem_with_spell(
        "rolled_damage",
        &SPARK.replace(
            "{ \"damage\": {",
            "{ \"rolled_damage\": { \"damage_roll\": { \"expression\": \"1d6\", \"die_results\": [6] }, \"damage_type\": \"fire\" } }, { \"damage\": {",
        ),
    );

    assert_eq!(problem, ContentProblem::DamageAlreadyRolled);
}

fn spark_with(additional_fields: &str) -> String {
    SPARK.replacen('{', &format!("{{ {additional_fields},"), 1)
}

#[test]
fn a_lasting_or_reaction_spell_that_cannot_work_is_rejected() {
    let armor_bonus: &str = "\"lasting_effects\": [{ \"armor_class_bonus\": { \"amount\": 1 } }]";
    for (test_name, text, expected_problem) in [
        (
            "effects_without_duration",
            spark_with(armor_bonus),
            ContentProblem::SpellDurationDoesNotFitItsEffects,
        ),
        (
            "duration_without_effects",
            spark_with("\"duration\": \"until_end_of_next_turn\""),
            ContentProblem::SpellDurationDoesNotFitItsEffects,
        ),
        (
            "no_rounds",
            spark_with(&format!(
                "{armor_bonus}, \"duration\": {{ \"concentration\": {{ \"rounds\": 0 }} }}"
            )),
            ContentProblem::SpellLastsNoRounds,
        ),
        (
            "nothing_to_end",
            spark_with("\"end_triggers\": [\"target_attacks\"]"),
            ContentProblem::NothingLeftToEnd,
        ),
        (
            "reaction_without_trigger",
            SPARK.replace("\"action\"", "\"reaction\""),
            ContentProblem::ReactionTriggersDoNotFitCastingTime,
        ),
        (
            "trigger_without_reaction",
            spark_with("\"reaction_triggers\": [\"hit_by_attack\"]"),
            ContentProblem::ReactionTriggersDoNotFitCastingTime,
        ),
        (
            "reaction_on_others",
            spark_with("\"reaction_triggers\": [\"hit_by_attack\"]")
                .replace("\"action\"", "\"reaction\""),
            ContentProblem::ReactionSpellDoesNotTargetItsCaster,
        ),
        (
            "caster_from_afar",
            SPARK.replace(
                "{ \"creatures\": { \"count\": 1, \"is_sight_required\": false } }",
                "\"self\"",
            ),
            ContentProblem::SpellRangeDoesNotFitItsTargets {
                range: SpellRange::Touch,
            },
        ),
        (
            "unknown_spell",
            spark_with(
                "\"duration\": \"until_end_of_next_turn\", \"lasting_effects\": [{ \"immunity_to_spell\": { \"spell_id\": \"spork\" } }]",
            ),
            ContentProblem::UnknownSpell {
                spell_id: String::from("spork"),
            },
        ),
    ] {
        assert_eq!(
            problem_with_spell(test_name, &text),
            expected_problem,
            "{test_name}"
        );
    }
}
