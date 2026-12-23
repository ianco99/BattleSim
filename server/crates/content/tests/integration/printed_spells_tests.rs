use std::path::Path;

use content::ContentLibrary;
use content::spells::SpellDefinition;
use rules::actions::{ActionTargeting, CastingTime, ReactionTrigger};
use rules::effects::{Effect, EffectDuration, EffectEndTrigger, EffectRequirement, LastingEffect};
use rules::rulesets::Edition;
use rules::spells::{Spell, SpellAttackKind, SpellResolution};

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
        ActionTargeting::Oneself => String::from("the caster"),
        ActionTargeting::Space => String::from("a free space"),
        ActionTargeting::Area { shape, .. } => shape.to_string(),
        ActionTargeting::Creatures {
            count,
            can_repeat_targets,
            is_sight_required,
            creature_type,
        } => {
            let target_count: u32 =
                spell.target_count_when_cast(count, casting_level, caster_level);
            let sight: &str = if is_sight_required { " in sight" } else { "" };
            let repeats: &str = if can_repeat_targets {
                ", repeats allowed"
            } else {
                ""
            };
            let only: String = match creature_type {
                Some(creature_type) => format!(" ({creature_type:?} only)"),
                None => String::new(),
            };
            format!("{target_count} target(s){sight}{only}{repeats}")
        }
    }
}

fn describe_lasting_part(spell: &Spell) -> String {
    let duration: String = match spell.duration {
        EffectDuration::Instantaneous => return String::new(),
        EffectDuration::Rounds { count } => format!("{count} round(s)"),
        EffectDuration::UntilEndOfNextTurn => String::from("until the next turn ends"),
        EffectDuration::Concentration { rounds } => format!("concentration, {rounds} rounds"),
    };
    let mut descriptions: Vec<String> = Vec::new();
    for lasting_effect in &spell.lasting_effects {
        descriptions.push(match lasting_effect {
            LastingEffect::RollBonus { dice } => format!("+{dice} to rolls"),
            LastingEffect::RollPenalty { dice } => format!("-{dice} to rolls"),
            LastingEffect::ArmorClassBonus { amount } => format!("+{amount} AC"),
            LastingEffect::ImposeCondition { condition } => format!("{condition:?}"),
            LastingEffect::AttackersHaveAdvantage => String::from("advantage against it"),
            _ => lasting_effect.to_string(),
        });
    }
    for end_trigger in &spell.end_triggers {
        descriptions.push(match end_trigger {
            EffectEndTrigger::TargetAttacks => String::from("ends on attacking"),
            EffectEndTrigger::TargetCastsSpell => String::from("ends on casting"),
            EffectEndTrigger::TargetDealsDamage => String::from("ends on dealing damage"),
            EffectEndTrigger::TargetIsAttacked => String::from("ends on being attacked"),
            _ => format!("ends on {end_trigger:?}"),
        });
    }
    for reaction_trigger in &spell.reaction_triggers {
        descriptions.push(match reaction_trigger {
            ReactionTrigger::JudgedByHand => String::from("judged by hand"),
            ReactionTrigger::HitByAttack => String::from("when hit"),
            ReactionTrigger::TargetedBySpell { spell_id } => format!("against {spell_id}"),
        });
    }
    format!("; {duration}: {}", descriptions.join(", "))
}

fn describe_power(spell: &Spell, casting_level: u32, caster_level: u32) -> String {
    let targets: String = describe_targets(spell, casting_level, caster_level);
    let effects: Vec<Effect> =
        spell.effects_when_cast(casting_level, caster_level, SPELLCASTING_MODIFIER);
    if effects.is_empty() {
        return targets;
    }
    format!("{targets}, {}", describe_effects(&effects))
}

fn describe(definition: &SpellDefinition) -> String {
    let spell: Spell = definition.create_spell();
    let casting_time: &str = match spell.casting_time {
        CastingTime::LongerThanATurn => "longer than a turn",
        CastingTime::Action => "action",
        CastingTime::BonusAction => "bonus action",
        CastingTime::Reaction => "reaction",
    };
    let resolution: String = match spell.resolution {
        SpellResolution::Automatic => String::from("automatic"),
        SpellResolution::AttackRoll {
            kind: SpellAttackKind::Melee,
        } => String::from("melee attack"),
        SpellResolution::AttackRoll {
            kind: SpellAttackKind::Ranged,
        } => String::from("ranged attack"),
        SpellResolution::HitPointPool { dice } => format!("{dice} hit points"),
        SpellResolution::SavingThrow {
            ability,
            is_damage_halved_on_success,
            is_repeated_each_turn,
        } => {
            let success: &str = if is_damage_halved_on_success {
                "half"
            } else {
                "none"
            };
            let repeated: &str = if is_repeated_each_turn {
                ", repeated each turn"
            } else {
                ""
            };
            format!("{ability} save for {success}{repeated}")
        }
    };
    let stronger_power: String = if spell.is_cantrip() {
        describe_power(&spell, Spell::CANTRIP_LEVEL, NEXT_CANTRIP_CASTER_LEVEL)
    } else {
        describe_power(&spell, spell.level + 1, FIRST_CASTER_LEVEL)
    };
    format!(
        "level {} {:?}, {casting_time}, {}, {resolution}: {}; stronger: {stronger_power}{}",
        spell.level,
        definition.school,
        spell.range,
        describe_power(&spell, spell.level, FIRST_CASTER_LEVEL),
        describe_lasting_part(&spell)
    )
}

fn assert_matches_the_printed_spells(edition: Edition, printed_spells: &[(&str, &str)]) {
    let library: ContentLibrary = ContentLibrary::load(edition, Path::new(CONTENT_FOLDER)).unwrap();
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
                "level 1 Evocation, action, 120 ft, automatic: 3 target(s) in sight, repeats allowed, 1d4+1 force; stronger: 4 target(s) in sight, repeats allowed, 1d4+1 force",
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
                "level 2 Evocation, action, 120 ft, ranged attack: 3 target(s), repeats allowed, 2d6 fire; stronger: 4 target(s), repeats allowed, 2d6 fire",
            ),
            (
                "fireball",
                "level 3 Evocation, action, 150 ft, Dexterity save for half: 20-ft-radius sphere, 8d6 fire; stronger: 20-ft-radius sphere, 9d6 fire",
            ),
            (
                "lightning-bolt",
                "level 3 Evocation, action, self, Dexterity save for half: 100-ft line, 5 ft wide, 8d6 lightning; stronger: 100-ft line, 5 ft wide, 9d6 lightning",
            ),
            (
                "bless",
                "level 1 Enchantment, action, 30 ft, automatic: 3 target(s); stronger: 4 target(s); concentration, 10 rounds: +1d4 to rolls",
            ),
            (
                "bane",
                "level 1 Enchantment, action, 30 ft, Charisma save for none: 3 target(s) in sight; stronger: 4 target(s) in sight; concentration, 10 rounds: -1d4 to rolls",
            ),
            (
                "hold-person",
                "level 2 Enchantment, action, 60 ft, Wisdom save for none, repeated each turn: 1 target(s) in sight (Humanoid only); stronger: 2 target(s) in sight (Humanoid only); concentration, 10 rounds: Paralyzed",
            ),
            (
                "shield",
                "level 1 Abjuration, reaction, self, automatic: the caster; stronger: the caster; 1 round(s): +5 AC, immune to magic-missile, when hit, against magic-missile",
            ),
            (
                "shield-of-faith",
                "level 1 Abjuration, bonus action, 60 ft, automatic: 1 target(s); stronger: 1 target(s); concentration, 100 rounds: +2 AC",
            ),
            (
                "guiding-bolt",
                "level 1 Evocation, action, 120 ft, ranged attack: 1 target(s), 4d6 radiant; stronger: 1 target(s), 5d6 radiant; until the next turn ends: advantage against it, ends on being attacked",
            ),
            (
                "invisibility",
                "level 2 Illusion, action, touch, automatic: 1 target(s); stronger: 2 target(s); concentration, 600 rounds: Invisible, ends on attacking, ends on casting",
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
                "level 1 Evocation, action, 120 ft, automatic: 3 target(s) in sight, repeats allowed, 1d4+1 force; stronger: 4 target(s) in sight, repeats allowed, 1d4+1 force",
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
                "level 2 Evocation, action, 120 ft, ranged attack: 3 target(s), repeats allowed, 2d6 fire; stronger: 4 target(s), repeats allowed, 2d6 fire",
            ),
            (
                "fireball",
                "level 3 Evocation, action, 150 ft, Dexterity save for half: 20-ft-radius sphere, 8d6 fire; stronger: 20-ft-radius sphere, 9d6 fire",
            ),
            (
                "lightning-bolt",
                "level 3 Evocation, action, self, Dexterity save for half: 100-ft line, 5 ft wide, 8d6 lightning; stronger: 100-ft line, 5 ft wide, 9d6 lightning",
            ),
            (
                "bless",
                "level 1 Enchantment, action, 30 ft, automatic: 3 target(s); stronger: 4 target(s); concentration, 10 rounds: +1d4 to rolls",
            ),
            (
                "bane",
                "level 1 Enchantment, action, 30 ft, Charisma save for none: 3 target(s) in sight; stronger: 4 target(s) in sight; concentration, 10 rounds: -1d4 to rolls",
            ),
            (
                "hold-person",
                "level 2 Enchantment, action, 60 ft, Wisdom save for none, repeated each turn: 1 target(s) in sight (Humanoid only); stronger: 2 target(s) in sight (Humanoid only); concentration, 10 rounds: Paralyzed",
            ),
            (
                "shield",
                "level 1 Abjuration, reaction, self, automatic: the caster; stronger: the caster; 1 round(s): +5 AC, immune to magic-missile, when hit, against magic-missile",
            ),
            (
                "shield-of-faith",
                "level 1 Abjuration, bonus action, 60 ft, automatic: 1 target(s); stronger: 1 target(s); concentration, 100 rounds: +2 AC",
            ),
            (
                "guiding-bolt",
                "level 1 Evocation, action, 120 ft, ranged attack: 1 target(s), 4d6 radiant; stronger: 1 target(s), 5d6 radiant; until the next turn ends: advantage against it, ends on being attacked",
            ),
            (
                "invisibility",
                "level 2 Illusion, action, touch, automatic: 1 target(s); stronger: 2 target(s); concentration, 600 rounds: Invisible, ends on attacking, ends on casting, ends on dealing damage",
            ),
        ],
    );
}
