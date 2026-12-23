use rules::attacks::DamageType;
use rules::combatants::{CreatureSize, CreatureType, Skill, SpecialSpeed, StatBlock};
use serde::Serialize;
use ts_rs::TS;

use crate::sheets::{AbilitySheet, AttackSheet, ResourceSheet, SpecialActionSheet, SpellSheet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SkillSheet {
    pub skill: Skill,
    pub bonus: i64,
    pub is_expert: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct StatBlockSheet {
    pub name: String,
    pub size: CreatureSize,
    pub creature_type: CreatureType,
    pub armor_class: u32,
    pub maximum_hit_points: u32,
    pub speed_in_feet: u32,
    pub special_speeds: Vec<SpecialSpeed>,
    pub proficiency_bonus: u32,
    pub abilities: Vec<AbilitySheet>,
    pub skills: Vec<SkillSheet>,
    pub traits: Vec<String>,
    pub resistances: Vec<String>,
    pub immunities: Vec<String>,
    pub vulnerabilities: Vec<String>,
    pub condition_immunities: Vec<String>,
    pub bonus_action_options: Vec<String>,
    pub multiattack: String,
    pub attacks: Vec<AttackSheet>,
    pub special_actions: Vec<SpecialActionSheet>,
    pub resources: Vec<ResourceSheet>,
    pub spell_difficulty_class: Option<u32>,
    pub spell_slots: Vec<u32>,
    pub spells: Vec<SpellSheet>,
}

impl StatBlockSheet {
    const SPELL_SLOT_LEVELS: u32 = 9;

    pub fn create(stat_block: &StatBlock) -> StatBlockSheet {
        let mut skills: Vec<SkillSheet> = Vec::new();
        for skill_proficiency in &stat_block.skill_proficiencies {
            skills.push(SkillSheet {
                skill: skill_proficiency.skill,
                bonus: stat_block
                    .ability_scores
                    .modifier(skill_proficiency.skill.ability())
                    + i64::from(skill_proficiency.bonus(stat_block.proficiency_bonus)),
                is_expert: skill_proficiency.is_expert,
            });
        }

        let mut condition_immunities: Vec<String> = Vec::new();
        for condition_kind in &stat_block.condition_immunities {
            condition_immunities.push(format!("{condition_kind:?}"));
        }

        let mut spell_slots: Vec<u32> = Vec::new();
        let mut spell_difficulty_class: Option<u32> = None;
        if let Some(spellcasting) = &stat_block.spellcasting {
            spell_difficulty_class = Some(
                spellcasting
                    .difficulty_class(&stat_block.ability_scores, stat_block.proficiency_bonus),
            );
            for slot_level in 1..=StatBlockSheet::SPELL_SLOT_LEVELS {
                spell_slots.push(spellcasting.spell_slots.count_at(slot_level));
            }
        }

        StatBlockSheet {
            name: stat_block.name.clone(),
            size: stat_block.size,
            creature_type: stat_block.creature_type,
            armor_class: stat_block.armor_class,
            maximum_hit_points: stat_block.maximum_hit_points,
            speed_in_feet: stat_block.speed_in_feet,
            special_speeds: stat_block.special_speeds.clone(),
            proficiency_bonus: stat_block.proficiency_bonus,
            abilities: AbilitySheet::all_of(stat_block),
            skills,
            traits: StatBlockSheet::names_of(&stat_block.traits),
            resistances: StatBlockSheet::describe_affinities(
                &stat_block.damage_affinities.resistances,
                &stat_block
                    .damage_affinities
                    .resistances_to_nonmagical_attacks,
            ),
            immunities: StatBlockSheet::describe_affinities(
                &stat_block.damage_affinities.immunities,
                &stat_block
                    .damage_affinities
                    .immunities_to_nonmagical_attacks,
            ),
            vulnerabilities: StatBlockSheet::names_of(
                &stat_block.damage_affinities.vulnerabilities,
            ),
            condition_immunities,
            bonus_action_options: StatBlockSheet::names_of(&stat_block.bonus_action_options),
            multiattack: stat_block.multiattack.to_string(),
            attacks: AttackSheet::all_of(stat_block),
            special_actions: SpecialActionSheet::all_of(stat_block),
            resources: ResourceSheet::all_of(stat_block),
            spell_difficulty_class,
            spell_slots,
            spells: SpellSheet::all_of(stat_block),
        }
    }

    fn describe_affinities(
        damage_types: &[DamageType],
        nonmagical_damage_types: &[DamageType],
    ) -> Vec<String> {
        let mut descriptions: Vec<String> = StatBlockSheet::names_of(damage_types);
        for damage_type in nonmagical_damage_types {
            descriptions.push(format!("{damage_type} from nonmagical attacks"));
        }
        descriptions
    }

    fn names_of<TNamed: ToString>(named_values: &[TNamed]) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for named_value in named_values {
            let name: String = named_value.to_string();
            if !names.contains(&name) {
                names.push(name);
            }
        }
        names
    }
}
