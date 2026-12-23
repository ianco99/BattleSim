use std::path::Path;

use content::ContentLibrary;
use content::characters::{
    AbilityScoreIncrease, CharacterBuilder, CharacterChoices, CharacterProblem, CharacterSheet,
};
use rules::attacks::{AttackBonus, AttackCost, AttackDefinition, DamageType};
use rules::combatants::{Ability, AbilityScores, CreatureTrait, ResourcePool, Skill, StatBlock};
use rules::effects::Effect;
use rules::rulesets::Edition;
use rules::spells::Spellcasting;

const CONTENT_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content");

struct Workshop {
    library: ContentLibrary,
}

impl Workshop {
    fn open(edition: Edition) -> Workshop {
        Workshop {
            library: ContentLibrary::load(edition, Path::new(CONTENT_FOLDER))
                .expect("the content loads"),
        }
    }

    fn choices(species_id: &str, class_id: &str, level: u32, scores: [u32; 6]) -> CharacterChoices {
        CharacterChoices {
            name: String::from("Test Hero"),
            species_id: species_id.to_string(),
            class_id: class_id.to_string(),
            background_id: None,
            level,
            base_ability_scores: AbilityScores {
                strength: scores[0],
                dexterity: scores[1],
                constitution: scores[2],
                intelligence: scores[3],
                wisdom: scores[4],
                charisma: scores[5],
            },
            ability_score_increases: Vec::new(),
            skills: Vec::new(),
            expert_skills: Vec::new(),
            option_ids: Vec::new(),
            weapon_ids: Vec::new(),
            mastered_weapon_ids: Vec::new(),
            armor_id: None,
            has_shield: false,
            spell_ids: Vec::new(),
            maximum_hit_points: None,
        }
    }

    fn build(&self, choices: &CharacterChoices) -> Result<CharacterSheet, CharacterProblem> {
        CharacterBuilder::new(&self.library, choices)?.build()
    }

    fn build_stat_block(&self, choices: &CharacterChoices) -> StatBlock {
        self.build(choices)
            .expect("the character is valid")
            .stat_block
    }
}

fn ids(texts: &[&str]) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for text in texts {
        ids.push(text.to_string());
    }
    ids
}

fn find_attack<'a>(stat_block: &'a StatBlock, name: &str) -> &'a AttackDefinition {
    for attack in &stat_block.attacks {
        if attack.name == name {
            return attack;
        }
    }
    panic!("{} has no attack called {name}", stat_block.name);
}

fn describe_first_damage(attack: &AttackDefinition) -> String {
    match &attack.hit_effects[0] {
        Effect::Damage { dice, damage_type } => format!("{dice} {damage_type}"),
        other => panic!("the first effect of {} is {other:?}", attack.name),
    }
}

fn find_resource<'a>(stat_block: &'a StatBlock, name: &str) -> &'a ResourcePool {
    for resource in &stat_block.resources {
        if resource.name == name {
            return resource;
        }
    }
    panic!("{} has no resource called {name}", stat_block.name);
}

fn sneak_attack_dice(stat_block: &StatBlock) -> String {
    for creature_trait in &stat_block.traits {
        if let CreatureTrait::SneakAttack { dice } = creature_trait {
            return dice.to_string();
        }
    }
    panic!("{} has no Sneak Attack", stat_block.name);
}

#[test]
fn both_editions_have_every_class_species_spell_and_piece_of_equipment() {
    for (edition, spell_count, weapon_count) in
        [(Edition::Srd51, 319, 37), (Edition::Srd52, 339, 38)]
    {
        let workshop: Workshop = Workshop::open(edition);
        assert_eq!(workshop.library.classes().len(), 12);
        assert_eq!(workshop.library.species().len(), 9);
        assert_eq!(workshop.library.spells().len(), spell_count);
        assert_eq!(workshop.library.weapons().len(), weapon_count);
        assert_eq!(workshop.library.armors().len(), 13);
    }
}

#[test]
fn every_class_can_be_built_with_every_species_at_every_level() {
    for edition in [Edition::Srd51, Edition::Srd52] {
        let workshop: Workshop = Workshop::open(edition);
        for class in workshop.library.classes() {
            for species in workshop.library.species() {
                for level in 1..=20 {
                    let choices: CharacterChoices =
                        Workshop::choices(&species.id, &class.id, level, [14; 6]);
                    if let Err(problem) = workshop.build(&choices) {
                        panic!("{} {} {level}: {problem}", species.id, class.id);
                    }
                }
            }
        }
    }
}

#[test]
fn a_2014_fighter_has_the_numbers_of_the_book() {
    let workshop: Workshop = Workshop::open(Edition::Srd51);
    let mut choices: CharacterChoices =
        Workshop::choices("hill-dwarf", "fighter", 5, [16, 12, 13, 10, 12, 8]);
    choices.armor_id = Some(String::from("chain-mail"));
    choices.has_shield = true;
    choices.weapon_ids = ids(&["longsword", "javelin"]);
    choices.option_ids = ids(&["fighting-style-dueling"]);
    choices.ability_score_increases = vec![AbilityScoreIncrease {
        ability: Ability::Strength,
        amount: 2,
    }];
    let fighter: StatBlock = workshop.build_stat_block(&choices);

    assert_eq!(fighter.proficiency_bonus, 3);
    assert_eq!(fighter.ability_scores.strength, 18);
    assert_eq!(fighter.ability_scores.constitution, 15);
    assert_eq!(fighter.maximum_hit_points, 10 + 2 + 4 * (6 + 2) + 5);
    assert_eq!(fighter.armor_class, 18);
    assert_eq!(fighter.speed_in_feet, 25);
    assert_eq!(
        describe_first_damage(find_attack(&fighter, "Longsword")),
        "1d8+6 slashing"
    );
    assert_eq!(
        find_attack(&fighter, "Longsword").attack_bonus,
        AttackBonus::Calculated {
            ability: Ability::Strength,
            is_proficient: true,
            extra_bonus: 0
        }
    );
    assert_eq!(fighter.multiattack.parts()[0].count, 2);
    assert_eq!(find_resource(&fighter, "Second Wind").maximum, 1);
    assert_eq!(find_resource(&fighter, "Action Surge").maximum, 1);
}

#[test]
fn a_rogue_uses_dexterity_and_grows_its_sneak_attack() {
    let workshop: Workshop = Workshop::open(Edition::Srd52);
    for (level, dice) in [
        (1, "1d6"),
        (2, "1d6"),
        (3, "2d6"),
        (11, "6d6"),
        (20, "10d6"),
    ] {
        let mut choices: CharacterChoices =
            Workshop::choices("halfling", "rogue", level, [8, 16, 12, 10, 12, 14]);
        choices.weapon_ids = ids(&["rapier"]);
        let rogue: StatBlock = workshop.build_stat_block(&choices);
        assert_eq!(sneak_attack_dice(&rogue), dice, "level {level}");
        assert_eq!(
            describe_first_damage(find_attack(&rogue, "Rapier")),
            "1d8+3 piercing"
        );
    }
}

#[test]
fn a_monk_fights_unarmed_and_unarmored() {
    let workshop: Workshop = Workshop::open(Edition::Srd51);
    let mut choices: CharacterChoices =
        Workshop::choices("human", "monk", 6, [9, 15, 13, 9, 15, 9]);
    let monk: StatBlock = workshop.build_stat_block(&choices);
    assert_eq!(monk.armor_class, 10 + 3 + 3);
    assert_eq!(monk.speed_in_feet, 45);
    assert_eq!(
        describe_first_damage(find_attack(&monk, "Unarmed Strike")),
        "1d6+3 bludgeoning"
    );
    assert_eq!(
        find_attack(&monk, "Unarmed Strike (bonus)").cost,
        AttackCost::BonusActionAfterAttack
    );
    assert_eq!(find_resource(&monk, "Ki").maximum, 6);

    choices.level = 20;
    let master: StatBlock = workshop.build_stat_block(&choices);
    assert_eq!(
        describe_first_damage(find_attack(&master, "Unarmed Strike")),
        "1d10+3 bludgeoning"
    );
    assert_eq!(master.saving_throw_proficiencies.len(), 6);
}

#[test]
fn a_barbarian_picks_the_better_armor_class_and_reaches_24() {
    let workshop: Workshop = Workshop::open(Edition::Srd51);
    let mut choices: CharacterChoices =
        Workshop::choices("half-orc", "barbarian", 20, [18, 14, 17, 8, 10, 10]);
    choices.has_shield = true;
    let barbarian: StatBlock = workshop.build_stat_block(&choices);
    assert_eq!(barbarian.ability_scores.strength, 24);
    assert_eq!(barbarian.ability_scores.constitution, 22);
    assert_eq!(barbarian.armor_class, 10 + 2 + 6 + 2);
    assert_eq!(barbarian.speed_in_feet, 40);

    choices.armor_id = Some(String::from("half-plate-armor"));
    assert_eq!(workshop.build_stat_block(&choices).armor_class, 15 + 2 + 2);
}

#[test]
fn a_cleric_always_prepares_the_spells_of_its_domain() {
    let workshop: Workshop = Workshop::open(Edition::Srd51);
    let mut choices: CharacterChoices =
        Workshop::choices("hill-dwarf", "cleric", 3, [10, 10, 14, 10, 15, 10]);
    choices.spell_ids = ids(&["sacred-flame", "guiding-bolt", "hold-person"]);
    let cleric: StatBlock = workshop.build_stat_block(&choices);
    let spellcasting: Spellcasting = cleric.spellcasting.expect("a cleric casts spells");
    let mut spell_ids: Vec<&str> = Vec::new();
    for spell in &spellcasting.spells {
        spell_ids.push(&spell.id);
    }
    assert_eq!(
        spell_ids,
        [
            "bless",
            "cure-wounds",
            "lesser-restoration",
            "spiritual-weapon",
            "sacred-flame",
            "guiding-bolt",
            "hold-person"
        ]
    );
    assert_eq!(spellcasting.ability, Ability::Wisdom);
    assert_eq!(spellcasting.spell_slots.count_at(1), 4);
    assert_eq!(spellcasting.spell_slots.count_at(2), 2);
}

#[test]
fn a_warlock_has_few_strong_slots() {
    let workshop: Workshop = Workshop::open(Edition::Srd52);
    let mut choices: CharacterChoices =
        Workshop::choices("tiefling", "warlock", 11, [8, 14, 14, 10, 12, 16]);
    choices.spell_ids = ids(&["eldritch-blast"]);
    choices.option_ids = ids(&["invocation-agonizing-blast", "legacy-infernal"]);
    let warlock: StatBlock = workshop.build_stat_block(&choices);
    let spellcasting: Spellcasting = warlock.spellcasting.expect("a warlock casts spells");
    let mut slot_counts: Vec<u32> = Vec::new();
    for slot_level in 1..=9 {
        slot_counts.push(spellcasting.spell_slots.count_at(slot_level));
    }
    assert_eq!(slot_counts, [0, 0, 0, 0, 3, 1, 0, 0, 0]);
    let eldritch_blast = spellcasting
        .spells
        .iter()
        .find(|spell| spell.id == "eldritch-blast")
        .expect("the cantrip was chosen");
    assert!(eldritch_blast.is_spellcasting_modifier_added);
    assert!(
        warlock
            .damage_affinities
            .resistances
            .contains(&DamageType::Fire)
    );
}

#[test]
fn choices_that_break_the_rules_are_refused() {
    let workshop: Workshop = Workshop::open(Edition::Srd52);
    let wizard: CharacterChoices = Workshop::choices("human", "wizard", 1, [8, 14, 14, 16, 12, 10]);

    let mut armored: CharacterChoices = wizard.clone();
    armored.armor_id = Some(String::from("plate-armor"));
    assert!(matches!(
        workshop.build(&armored),
        Err(CharacterProblem::NotTrainedWith { .. })
    ));

    let mut healing: CharacterChoices = wizard.clone();
    healing.spell_ids = ids(&["cure-wounds"]);
    assert!(matches!(
        workshop.build(&healing),
        Err(CharacterProblem::SpellNotOnClassList { .. })
    ));

    let mut ambitious: CharacterChoices = wizard.clone();
    ambitious.spell_ids = ids(&["fireball"]);
    assert_eq!(
        workshop.build(&ambitious),
        Err(CharacterProblem::SpellLevelTooHigh {
            spell_name: String::from("Fireball"),
            spell_level: 3,
            highest_level: 1
        })
    );

    let mut strong: CharacterChoices = wizard.clone();
    strong.ability_score_increases = vec![AbilityScoreIncrease {
        ability: Ability::Strength,
        amount: 1,
    }];
    assert_eq!(
        workshop.build(&strong),
        Err(CharacterProblem::TooManyAbilityScorePoints {
            spent_points: 1,
            available_points: 0
        })
    );

    let mut sneaky: CharacterChoices = wizard.clone();
    sneaky.skills = vec![Skill::Stealth, Skill::Acrobatics];
    assert_eq!(
        workshop.build(&sneaky),
        Err(CharacterProblem::SkillNotOffered {
            skill: Skill::Acrobatics
        })
    );

    let mut confused: CharacterChoices = wizard;
    confused.option_ids = ids(&["fighting-style-archery"]);
    assert!(matches!(
        workshop.build(&confused),
        Err(CharacterProblem::OptionNotOffered { .. })
    ));
}

#[test]
fn a_character_cannot_have_more_options_or_spells_than_its_level_allows() {
    let workshop: Workshop = Workshop::open(Edition::Srd51);
    let mut fighter: CharacterChoices =
        Workshop::choices("human", "fighter", 1, [15, 14, 13, 12, 10, 8]);
    fighter.option_ids = ids(&["fighting-style-defense", "fighting-style-dueling"]);
    assert!(matches!(
        workshop.build(&fighter),
        Err(CharacterProblem::TooManyOptions {
            chosen_count: 2,
            allowed_count: 1,
            ..
        })
    ));
    fighter.level = 10;
    assert!(workshop.build(&fighter).is_ok());

    let mut sorcerer: CharacterChoices =
        Workshop::choices("human", "sorcerer", 1, [8, 14, 13, 12, 10, 15]);
    sorcerer.spell_ids = ids(&["shield", "sleep", "magic-missile"]);
    assert_eq!(
        workshop.build(&sorcerer),
        Err(CharacterProblem::TooManySpells {
            chosen_count: 3,
            allowed_count: 2
        })
    );
    sorcerer.level = 2;
    assert!(workshop.build(&sorcerer).is_ok());
}
