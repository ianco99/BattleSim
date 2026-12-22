use std::path::Path;

use content::ContentLibrary;
use content::spells::SpellDefinition;
use rules::actions::ActionCost;
use rules::effects::{Effect, EffectRequirement};
use rules::rulesets::Edition;
use rules::spells::{Spell, SpellAttackKind, SpellResolution, SpellTargeting};

const CONTENT_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content");
const SPELLCASTING_MODIFIER: i64 = 3;
const FIRST_CASTER_LEVEL: u32 = 1;
const NEXT_CANTRIP_CASTER_LEVEL: u32 = 5;

fn describe_effects(effects: &[Effect]) -> String {
    let mut descriptions: Vec<String> = Vec::new();
    for effect in effects {
        descriptions.push(match effect {
            Effect::Damage { dice, damage_type } => format!("{dice} {damage_type}"),
            Effect::Heal { dice } => format!("heals {dice}"),
            Effect::OnlyIf {
                requirement: EffectRequirement::TargetIsNot { creature_type },
                effects,
            } => format!("not {creature_type:?}: {}", describe_effects(effects)),
            other_effect => format!("{other_effect:?}"),
        });
    }
    descriptions.join(", ")
}

fn describe_targets(spell: &Spell, casting_level: u32, caster_level: u32) -> String {
    match spell.targeting {
        SpellTargeting::Area { shape } => shape.to_string(),
        SpellTargeting::Creatures {
            count,
            is_sight_required,
        } => {
            let target_count: u32 =
                spell.target_count_when_cast(count, casting_level, caster_level);
            let sight: &str = if is_sight_required { " in sight" } else { "" };
            format!("{target_count} target(s){sight}")
        }
    }
}

fn describe_power(spell: &Spell, casting_level: u32, caster_level: u32) -> String {
    format!(
        "{}, {}",
        describe_targets(spell, casting_level, caster_level),
        describe_effects(&spell.effects_when_cast(
            casting_level,
            caster_level,
            SPELLCASTING_MODIFIER
        ))
    )
}

fn describe(definition: &SpellDefinition) -> String {
    let spell: Spell = definition.create_spell();
    let casting_time: &str = match spell.casting_time {
        ActionCost::Action => "action",
        ActionCost::BonusAction => "bonus action",
    };
    let resolution: String = match spell.resolution {
        SpellResolution::Automatic => String::from("automatic"),
        SpellResolution::AttackRoll {
            kind: SpellAttackKind::Melee,
        } => String::from("melee attack"),
        SpellResolution::AttackRoll {
            kind: SpellAttackKind::Ranged,
        } => String::from("ranged attack"),
        SpellResolution::SavingThrow {
            ability,
            is_damage_halved_on_success,
        } => {
            let success: &str = if is_damage_halved_on_success {
                "half"
            } else {
                "none"
            };
            format!("{ability} save for {success}")
        }
    };
    let stronger_power: String = if spell.is_cantrip() {
        describe_power(&spell, Spell::CANTRIP_LEVEL, NEXT_CANTRIP_CASTER_LEVEL)
    } else {
        describe_power(&spell, spell.level + 1, FIRST_CASTER_LEVEL)
    };
    format!(
        "level {} {:?}, {casting_time}, {}, {resolution}: {}; stronger: {stronger_power}",
        spell.level,
        definition.school,
        spell.range,
        describe_power(&spell, spell.level, FIRST_CASTER_LEVEL)
    )
}

fn assert_matches_the_printed_spells(edition: Edition, printed_spells: &[(&str, &str)]) {
    let library: ContentLibrary = ContentLibrary::load(edition, Path::new(CONTENT_FOLDER)).unwrap();
    assert_eq!(library.spells().len(), printed_spells.len());

    for (spell_id, printed_description) in printed_spells {
        let definition: &SpellDefinition = library.find_spell(spell_id).unwrap();
        assert_eq!(describe(definition), *printed_description, "{spell_id}");
        assert!(definition.components.is_verbal, "{spell_id}");
    }
}

#[test]
fn the_2014_spells_have_the_numbers_printed_in_the_srd() {
    assert_matches_the_printed_spells(
        Edition::Srd51,
        &[
            (
                "fire-bolt",
                "level 0 Evocation, action, 120 ft, ranged attack: 1 target(s), 1d10 fire; stronger: 1 target(s), 2d10 fire",
            ),
            (
                "sacred-flame",
                "level 0 Evocation, action, 60 ft, Dexterity save for none: 1 target(s) in sight, 1d8 radiant; stronger: 1 target(s) in sight, 2d8 radiant",
            ),
            (
                "poison-spray",
                "level 0 Conjuration, action, 10 ft, Constitution save for none: 1 target(s) in sight, 1d12 poison; stronger: 1 target(s) in sight, 2d12 poison",
            ),
            (
                "magic-missile",
                "level 1 Evocation, action, 120 ft, automatic: 3 target(s) in sight, 1d4+1 force; stronger: 4 target(s) in sight, 1d4+1 force",
            ),
            (
                "burning-hands",
                "level 1 Evocation, action, self, Dexterity save for half: 15-ft cone, 3d6 fire; stronger: 15-ft cone, 4d6 fire",
            ),
            (
                "cure-wounds",
                "level 1 Evocation, action, touch, automatic: 1 target(s), not Undead: not Construct: heals 1d8+3; stronger: 1 target(s), not Undead: not Construct: heals 2d8+3",
            ),
            (
                "healing-word",
                "level 1 Evocation, bonus action, 60 ft, automatic: 1 target(s) in sight, not Undead: not Construct: heals 1d4+3; stronger: 1 target(s) in sight, not Undead: not Construct: heals 2d4+3",
            ),
            (
                "inflict-wounds",
                "level 1 Necromancy, action, touch, melee attack: 1 target(s), 3d10 necrotic; stronger: 1 target(s), 4d10 necrotic",
            ),
            (
                "scorching-ray",
                "level 2 Evocation, action, 120 ft, ranged attack: 3 target(s), 2d6 fire; stronger: 4 target(s), 2d6 fire",
            ),
            (
                "fireball",
                "level 3 Evocation, action, 150 ft, Dexterity save for half: 20-ft-radius sphere, 8d6 fire; stronger: 20-ft-radius sphere, 9d6 fire",
            ),
            (
                "lightning-bolt",
                "level 3 Evocation, action, self, Dexterity save for half: 100-ft line, 5 ft wide, 8d6 lightning; stronger: 100-ft line, 5 ft wide, 9d6 lightning",
            ),
        ],
    );
}

#[test]
fn the_2024_spells_have_the_numbers_printed_in_the_srd() {
    assert_matches_the_printed_spells(
        Edition::Srd52,
        &[
            (
                "fire-bolt",
                "level 0 Evocation, action, 120 ft, ranged attack: 1 target(s), 1d10 fire; stronger: 1 target(s), 2d10 fire",
            ),
            (
                "sacred-flame",
                "level 0 Evocation, action, 60 ft, Dexterity save for none: 1 target(s) in sight, 1d8 radiant; stronger: 1 target(s) in sight, 2d8 radiant",
            ),
            (
                "poison-spray",
                "level 0 Necromancy, action, 30 ft, ranged attack: 1 target(s), 1d12 poison; stronger: 1 target(s), 2d12 poison",
            ),
            (
                "magic-missile",
                "level 1 Evocation, action, 120 ft, automatic: 3 target(s) in sight, 1d4+1 force; stronger: 4 target(s) in sight, 1d4+1 force",
            ),
            (
                "burning-hands",
                "level 1 Evocation, action, self, Dexterity save for half: 15-ft cone, 3d6 fire; stronger: 15-ft cone, 4d6 fire",
            ),
            (
                "cure-wounds",
                "level 1 Abjuration, action, touch, automatic: 1 target(s), heals 2d8+3; stronger: 1 target(s), heals 4d8+3",
            ),
            (
                "healing-word",
                "level 1 Abjuration, bonus action, 60 ft, automatic: 1 target(s) in sight, heals 2d4+3; stronger: 1 target(s) in sight, heals 4d4+3",
            ),
            (
                "inflict-wounds",
                "level 1 Necromancy, action, touch, Constitution save for half: 1 target(s), 2d10 necrotic; stronger: 1 target(s), 3d10 necrotic",
            ),
            (
                "scorching-ray",
                "level 2 Evocation, action, 120 ft, ranged attack: 3 target(s), 2d6 fire; stronger: 4 target(s), 2d6 fire",
            ),
            (
                "fireball",
                "level 3 Evocation, action, 150 ft, Dexterity save for half: 20-ft-radius sphere, 8d6 fire; stronger: 20-ft-radius sphere, 9d6 fire",
            ),
            (
                "lightning-bolt",
                "level 3 Evocation, action, self, Dexterity save for half: 100-ft line, 5 ft wide, 8d6 lightning; stronger: 100-ft line, 5 ft wide, 9d6 lightning",
            ),
        ],
    );
}
