use std::path::Path;

use content::ContentLibrary;
use content::monsters::MonsterDefinition;
use content::stat_block_text::{StatBlockReader, StatBlockReading};
use rules::actions::{ActionTargeting, SpecialActionCost, SpecialActionDefinition};
use rules::attacks::{AttackBonus, AttackDefinition, AttackRange, DamageType};
use rules::battlefields::AreaShape;
use rules::combatants::{Ability, CreatureTrait, CreatureType, MovementKind, SavingThrow};
use rules::conditions::{ConditionDuration, ConditionKind};
use rules::dice::DiceExpression;
use rules::effects::{Effect, EffectRequirement};
use rules::rulesets::Edition;

const CONTENT_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content");

const MARSH_WARDEN: &str = "MARSH WARDEN
Large monstrosity, neutral evil
Armor Class 15 (natural armor)
Hit Points 75 (10d10 + 20)
Speed 30 ft., swim 40 ft.
STR DEX CON INT WIS CHA
18 (+4) 12 (+1) 14 (+2) 8 (−1) 13 (+1) 10 (+0)
Saving Throws Str +7, Con +5
Skills Perception +4, Stealth +7
Damage Resistances cold; bludgeoning, piercing, and
slashing from nonmagical attacks
Condition Immunities charmed, exhaustion
Senses darkvision 60 ft., passive Perception 14
Languages Common
Challenge 5 (1,800 XP)
Amphibious. The warden can breathe air and water.
Magic Resistance. The warden has advantage on saving throws against spells and other magical effects.
Innate Spellcasting. The warden's innate spellcasting ability is Wisdom (spell save DC 12). It can
innately cast the following spells, requiring no material components:
At will: light
1/day each: bless, fireball
Actions
Multiattack. The warden makes three attacks: one with its bite and two with its claws.
Bite. Melee Weapon Attack: +7 to hit, reach 5 ft., one target. Hit: 13 (2d8 + 4) piercing damage plus
3 (1d6) poison damage, and the target must succeed on a DC 13 Constitution saving throw or be
poisoned for 1 minute. The target can repeat the saving throw at the end of each of its turns,
ending the effect on itself on a success.
Claw. Melee Weapon Attack: +7 to hit, reach 10 ft., one target. Hit: 11 (2d6 + 4) slashing damage. If the
target is a Medium or smaller creature, it is grappled (escape DC 15).
Mud Spout (Recharge 5–6). The warden spews mud in a 30-foot cone. Each creature in that area must make
a DC 13 Dexterity saving throw, taking 21 (6d6) bludgeoning damage on a failed save, or half as much
damage on a successful one.
Deep Breath (2/Day). The warden inhales the mist around it and learns where every creature stands.
Reactions
Parry. The warden adds 3 to its AC against one melee attack that would hit it.
Legendary Actions
The warden can take 3 legendary actions, choosing from the options below.
Claw Attack. The warden makes one claw attack.
Tail Sweep (Costs 2 Actions). Each creature within 10 feet of the warden must succeed on a DC 15
Strength saving throw or take 9 (2d4 + 4) bludgeoning damage and be knocked prone.";

const ASHEN_JUDGE: &str = "Ashen Judge
Medium Fiend (Devil), Lawful Evil
AC 17 Initiative +6 (16)
HP 82 (11d8 + 33)
Speed 30 ft., Fly 60 ft. (hover)
MOD SAVE MOD SAVE MOD SAVE
Str 12 +1 +1 Dex 16 +3 +6 Con 17 +3 +3
Int 13 +1 +1 Wis 14 +2 +2 Cha 18 +4 +7
Skills Insight +8, Perception +5
Resistances Cold
Immunities Fire, Poison; Poisoned
Senses Darkvision 120 ft.; Passive Perception 15
Languages Infernal; telepathy 60 ft.
CR 6 (XP 2,300; PB +3)
Traits
Calm Ruling. The judge has Advantage on saving throws against being Charmed or Frightened.
Actions
Multiattack. The judge makes two Ember Mace attacks. It can replace one attack with a use of Verdict.
Ember Mace. Melee Attack Roll: +6, reach 5 ft. Hit: 6 (1d6 + 3) Bludgeoning damage plus 7 (2d6) Fire damage.
Cinder Bolt. Ranged Attack Roll: +7, range 120 ft. Hit: 13 (3d8) Fire damage, and the target has the
Blinded condition until the end of its next turn.
Verdict. Wisdom Saving Throw: DC 15, one creature the judge can see within 60 feet. First
Failure: The target has the Restrained condition and repeats the save at the end of its next turn, ending
the effect on itself on a success. Second Failure: The target has the Petrified condition instead of the
Restrained condition.
Bonus Actions
Glide. The judge takes the Dash or Disengage action.";

fn library(edition: Edition) -> ContentLibrary {
    ContentLibrary::load(edition, Path::new(CONTENT_FOLDER)).unwrap()
}

fn read(edition: Edition, text: &str) -> (ContentLibrary, StatBlockReading) {
    let library: ContentLibrary = library(edition);
    let reader: StatBlockReader = StatBlockReader::create().unwrap();
    let mut reading: StatBlockReading = reader.read(text, &library);
    reading.monster.id = "pasted-monster".to_string();
    (library, reading)
}

fn attack<'monster>(
    monster: &'monster MonsterDefinition,
    name: &str,
) -> &'monster AttackDefinition {
    monster
        .attacks
        .iter()
        .find(|attack: &&AttackDefinition| attack.name == name)
        .unwrap()
}

fn special_action<'monster>(
    monster: &'monster MonsterDefinition,
    name: &str,
) -> &'monster SpecialActionDefinition {
    monster
        .special_actions
        .iter()
        .find(|special_action: &&SpecialActionDefinition| special_action.name == name)
        .unwrap()
}

fn damage(dice: &str, damage_type: DamageType) -> Effect {
    Effect::Damage {
        dice: DiceExpression::parse(dice).unwrap(),
        damage_type,
    }
}

#[test]
fn the_numbers_of_a_2014_stat_block_are_read() {
    let (library, reading): (ContentLibrary, StatBlockReading) = read(Edition::Srd51, MARSH_WARDEN);
    let monster: &MonsterDefinition = &reading.monster;
    assert!(reading.missing_parts.is_empty());
    assert_eq!(monster.display_name, "Marsh Warden");
    assert_eq!(monster.creature_type, CreatureType::Monstrosity);
    assert_eq!(monster.armor_class, 15);
    assert!(!monster.is_wearing_armor);
    assert_eq!(monster.hit_points.average, 75);
    assert_eq!(
        monster.hit_points.dice,
        Some(DiceExpression::parse("10d10+20").unwrap())
    );
    assert_eq!(monster.speed_in_feet, 30);
    assert_eq!(
        monster.special_speeds[0].movement_kind,
        MovementKind::Swimming
    );
    assert_eq!(monster.special_speeds[0].in_feet, 40);
    assert_eq!(monster.ability_scores.strength, 18);
    assert_eq!(monster.ability_scores.charisma, 10);
    assert_eq!(
        monster.saving_throw_proficiencies,
        [Ability::Strength, Ability::Constitution]
    );
    assert!(!monster.skill_proficiencies[0].is_expert);
    assert!(monster.skill_proficiencies[1].is_expert);
    assert_eq!(monster.damage_affinities.resistances, [DamageType::Cold]);
    assert_eq!(
        monster
            .damage_affinities
            .resistances_to_nonmagical_attacks
            .len(),
        3
    );
    assert_eq!(monster.condition_immunities, [ConditionKind::Charmed]);
    assert!(monster.is_immune_to_exhaustion);
    library.check_monster(monster).unwrap();
}

#[test]
fn the_attacks_of_a_2014_stat_block_are_read() {
    let (_, reading): (ContentLibrary, StatBlockReading) = read(Edition::Srd51, MARSH_WARDEN);
    let monster: &MonsterDefinition = &reading.monster;
    let saving_throw: SavingThrow = SavingThrow {
        ability: Ability::Constitution,
        difficulty_class: 13,
    };
    let bite: &AttackDefinition = attack(monster, "Bite");
    assert_eq!(
        bite.attack_bonus,
        AttackBonus::Calculated {
            ability: Ability::Strength,
            is_proficient: true,
            extra_bonus: 0,
        }
    );
    assert_eq!(
        bite.hit_effects,
        [
            damage("2d8+4", DamageType::Piercing),
            damage("1d6", DamageType::Poison),
            Effect::RequireSavingThrow {
                saving_throw,
                failure_effects: vec![Effect::ApplyCondition {
                    condition: ConditionKind::Poisoned,
                    duration: ConditionDuration::UntilSaved {
                        saving_throw,
                        maximum_turns: 10,
                    },
                }],
                is_damage_halved_on_success: false,
            },
        ]
    );
    let claw: &AttackDefinition = attack(monster, "Claw");
    assert_eq!(claw.range, AttackRange::Melee { reach_in_feet: 10 });
    assert!(matches!(
        &claw.hit_effects[1],
        Effect::OnlyIf {
            requirement: EffectRequirement::TargetIsNoLargerThan { .. },
            ..
        }
    ));
    assert_eq!(monster.multiattack.to_string(), "Bite, Claw x2");
}

#[test]
fn the_special_actions_of_a_2014_stat_block_are_read() {
    let (_, reading): (ContentLibrary, StatBlockReading) = read(Edition::Srd51, MARSH_WARDEN);
    let monster: &MonsterDefinition = &reading.monster;
    let mud_spout: &SpecialActionDefinition = special_action(monster, "Mud Spout");
    assert_eq!(mud_spout.recharge.unwrap().lowest_roll, 5);
    assert_eq!(
        mud_spout.targeting,
        ActionTargeting::Area {
            shape: AreaShape::Cone { length_in_feet: 30 },
            is_sparing_allies: false,
        }
    );
    assert_eq!(
        mud_spout.effects,
        [Effect::RequireSavingThrow {
            saving_throw: SavingThrow {
                ability: Ability::Dexterity,
                difficulty_class: 13,
            },
            failure_effects: vec![damage("6d6", DamageType::Bludgeoning)],
            is_damage_halved_on_success: true,
        }]
    );

    let deep_breath: &SpecialActionDefinition = special_action(monster, "Deep Breath");
    assert!(deep_breath.effects.is_empty());
    assert!(deep_breath.manual_effect.is_some());
    assert_eq!(
        deep_breath.resource_cost.as_ref().unwrap().resource,
        "Deep Breath"
    );

    let claw_attack: &SpecialActionDefinition = special_action(monster, "Claw Attack");
    assert_eq!(claw_attack.cost, SpecialActionCost::Legendary);
    assert_eq!(
        claw_attack.effects,
        [Effect::MakeAttack {
            attack_name: "Claw".to_string()
        }]
    );
    let tail_sweep: &SpecialActionDefinition = special_action(monster, "Tail Sweep");
    assert_eq!(tail_sweep.resource_cost.as_ref().unwrap().amount, 2);
    assert!(matches!(
        &tail_sweep.effects[0],
        Effect::RequireSavingThrow { failure_effects, .. } if failure_effects.len() == 2
    ));
}

#[test]
fn the_traits_and_spells_of_a_2014_stat_block_are_read() {
    let (_, reading): (ContentLibrary, StatBlockReading) = read(Edition::Srd51, MARSH_WARDEN);
    let monster: &MonsterDefinition = &reading.monster;
    assert_eq!(
        monster.traits,
        [
            CreatureTrait::MagicResistance,
            CreatureTrait::Parry {
                armor_class_bonus: 3
            },
        ]
    );
    assert_eq!(monster.manual_features[0].display_name, "Amphibious");
    let innate_castings = &monster.spellcasting.as_ref().unwrap().innate_castings;
    assert_eq!(innate_castings.len(), 3);
    assert_eq!(innate_castings[0].daily_uses, None);
    assert_eq!(innate_castings[2].spell_id, "fireball");
    assert_eq!(innate_castings[2].daily_uses, Some(1));
}

#[test]
fn a_2024_stat_block_is_read() {
    let (library, reading): (ContentLibrary, StatBlockReading) = read(Edition::Srd52, ASHEN_JUDGE);
    let monster: &MonsterDefinition = &reading.monster;
    assert!(reading.missing_parts.is_empty());
    assert_eq!(monster.initiative_bonus, Some(6));
    assert_eq!(monster.ability_scores.wisdom, 14);
    assert_eq!(
        monster.saving_throw_proficiencies,
        [Ability::Dexterity, Ability::Charisma]
    );
    assert_eq!(
        monster.damage_affinities.immunities,
        [DamageType::Fire, DamageType::Poison]
    );
    assert_eq!(monster.condition_immunities, [ConditionKind::Poisoned]);
    assert_eq!(monster.special_speeds[0].in_feet, 60);
    assert_eq!(monster.traits.len(), 2);
    assert_eq!(monster.bonus_action_options.len(), 2);
    assert_eq!(
        monster.multiattack.to_string(),
        "Ember Mace, Ember Mace or Verdict"
    );
    assert_eq!(
        attack(monster, "Cinder Bolt").hit_effects[1],
        Effect::ApplyCondition {
            condition: ConditionKind::Blinded,
            duration: ConditionDuration::UntilEndOfNextTurn,
        }
    );
    library.check_monster(monster).unwrap();
}

#[test]
fn a_second_failure_makes_the_effect_worse() {
    let (_, reading): (ContentLibrary, StatBlockReading) = read(Edition::Srd52, ASHEN_JUDGE);
    let verdict: &SpecialActionDefinition = special_action(&reading.monster, "Verdict");
    let Effect::RequireSavingThrow {
        failure_effects, ..
    } = &verdict.effects[0]
    else {
        panic!("the verdict needs a saving throw");
    };
    let Effect::StartLastingEffects {
        lasting_effect_group,
    } = &failure_effects[0]
    else {
        panic!("the verdict starts a lasting effect");
    };
    assert_eq!(
        lasting_effect_group.effects_of_failing_again,
        [Effect::ApplyCondition {
            condition: ConditionKind::Petrified,
            duration: ConditionDuration::UntilRemoved,
        }]
    );
}

#[test]
fn a_condition_that_is_only_mentioned_is_left_to_the_dungeon_master() {
    let text: String = MARSH_WARDEN.replace(
        "Deep Breath (2/Day). The warden inhales the mist around it and learns where every creature stands.",
        "Mock. One creature charmed by the warden must make a DC 12 Wisdom saving throw. If the target is frightened, it is stunned.",
    );
    let (_, reading): (ContentLibrary, StatBlockReading) = read(Edition::Srd51, &text);
    let mock: &SpecialActionDefinition = special_action(&reading.monster, "Mock");
    assert!(mock.effects.is_empty());
    assert!(
        mock.manual_effect
            .as_ref()
            .unwrap()
            .contains("it is stunned")
    );
}

#[test]
fn a_plain_teleport_is_read() {
    let text: String = MARSH_WARDEN.replace(
        "Deep Breath (2/Day). The warden inhales the mist around it and learns where every creature stands.",
        "Mist Step (Recharge 5-6). The warden magically teleports, along with any equipment it is wearing or carrying, up to 60 feet to an unoccupied space it can see.",
    );
    let (library, reading): (ContentLibrary, StatBlockReading) = read(Edition::Srd51, &text);
    let mist_step: &SpecialActionDefinition = special_action(&reading.monster, "Mist Step");
    assert_eq!(mist_step.targeting, ActionTargeting::Space);
    assert_eq!(mist_step.range_in_feet, 60);
    assert_eq!(mist_step.manual_effect, None);
    library.check_monster(&reading.monster).unwrap();
}

#[test]
fn missing_parts_are_listed() {
    let (_, reading): (ContentLibrary, StatBlockReading) = read(
        Edition::Srd51,
        "Nameless Thing\nArmor Class 12\nSpeed 20 ft.",
    );
    assert_eq!(reading.monster.armor_class, 12);
    assert_eq!(
        reading.missing_parts,
        ["challenge rating", "hit points", "ability scores"]
    );
}

#[test]
fn text_that_is_no_stat_block_does_not_break_the_reader() {
    for text in [
        "",
        "\n\n",
        "Actions",
        "Traits\nActions\nReactions",
        "(((",
        "5 5 5\nHit: ",
    ] {
        read(Edition::Srd51, text);
        read(Edition::Srd52, text);
    }
}
