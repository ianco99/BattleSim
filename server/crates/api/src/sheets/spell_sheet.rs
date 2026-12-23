use rules::actions::{ActionTargeting, CastingTime};
use rules::combatants::StatBlock;
use rules::effects::Effect;
use rules::spells::{InnateCasting, Spell, SpellRepeat, SpellResolution, Spellcasting};
use serde::Serialize;
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SpellSheet {
    pub spell_index: usize,
    pub spell_id: String,
    pub name: String,
    pub level: u32,
    pub innate_uses: Option<String>,
    pub casting_time: String,
    pub range: String,
    pub range_in_feet: u32,
    pub targeting: ActionTargeting,
    pub additional_targets_per_level: u32,
    pub is_stronger_at_higher_levels: bool,
    pub resolution: String,
    pub effects: String,
    pub is_concentration: bool,
    pub repeat: Option<SpellRepeat>,
    pub is_castable_in_battle: bool,
    pub is_run_by_hand: bool,
}

impl SpellSheet {
    const DESCRIPTION_SEPARATOR: &'static str = "; ";

    pub fn all_of(stat_block: &StatBlock) -> Vec<SpellSheet> {
        let mut spell_sheets: Vec<SpellSheet> = Vec::new();
        if let Some(spellcasting) = &stat_block.spellcasting {
            for (spell_index, spell) in spellcasting.spells.iter().enumerate() {
                spell_sheets.push(SpellSheet::create(
                    spell_index,
                    spell,
                    spellcasting,
                    stat_block,
                ));
            }
        }
        spell_sheets
    }

    pub fn describe_casting_time(casting_time: CastingTime) -> &'static str {
        match casting_time {
            CastingTime::Action => "action",
            CastingTime::BonusAction => "bonus action",
            CastingTime::Reaction => "reaction",
            CastingTime::LongerThanATurn => "longer than a turn",
        }
    }

    fn describe_innate_uses(
        spell: &Spell,
        spellcasting: &Spellcasting,
        stat_block: &StatBlock,
    ) -> Option<String> {
        let innate_casting: &InnateCasting = spellcasting.innate_casting_of(&spell.id)?;
        let resource_name: &str = match &innate_casting.resource_cost {
            Some(resource_cost) => &resource_cost.resource,
            None => return Some(String::from("at will")),
        };
        for resource in &stat_block.resources {
            if resource.name == resource_name {
                return Some(format!("{} per day", resource.maximum));
            }
        }
        None
    }

    fn create(
        spell_index: usize,
        spell: &Spell,
        spellcasting: &Spellcasting,
        stat_block: &StatBlock,
    ) -> SpellSheet {
        let modifier: i64 = spellcasting.modifier(&stat_block.ability_scores);
        let difficulty_class: u32 =
            spellcasting.difficulty_class(&stat_block.ability_scores, stat_block.proficiency_bonus);
        let mut effects: Vec<Effect> =
            spell.effects_when_cast(spell.level, spellcasting.caster_level, modifier);
        if let Some(lasting_effect_group) = spell.lasting_part_when_cast(
            spell.level,
            spellcasting.caster_level,
            modifier,
            difficulty_class,
        ) {
            effects.push(spell.start_of_lasting_part(lasting_effect_group));
        }
        let mut descriptions: Vec<String> = Vec::new();
        if spell.targeting == ActionTargeting::Space {
            descriptions.push(String::from("teleports to a free space"));
        }
        if !effects.is_empty() {
            descriptions.push(Effect::describe_all(&effects));
        }
        if let Some(lasting_area) = &spell.lasting_area {
            descriptions.push(lasting_area.to_string());
        }
        let targeting: ActionTargeting = match spell.targeting {
            ActionTargeting::Creatures {
                count,
                can_repeat_targets,
                is_sight_required,
                creature_type,
            } => ActionTargeting::Creatures {
                count: spell.target_count_when_cast(count, spell.level, spellcasting.caster_level),
                can_repeat_targets,
                is_sight_required,
                creature_type,
            },
            other_targeting => other_targeting,
        };

        SpellSheet {
            spell_index,
            spell_id: spell.id.clone(),
            name: spell.name.clone(),
            level: spell.level,
            innate_uses: SpellSheet::describe_innate_uses(spell, spellcasting, stat_block),
            casting_time: SpellSheet::describe_casting_time(spell.casting_time).to_string(),
            range: spell.range.to_string(),
            range_in_feet: spell.range.in_feet(),
            targeting,
            additional_targets_per_level: if spell.is_cantrip() {
                0
            } else {
                spell.scaling.additional_targets
            },
            is_stronger_at_higher_levels: spell.scaling.is_changing_the_spell(),
            resolution: match spell.resolution {
                SpellResolution::Automatic => String::new(),
                SpellResolution::AttackRoll { .. } => format!(
                    "{:+} to hit",
                    spellcasting
                        .attack_bonus(&stat_block.ability_scores, stat_block.proficiency_bonus)
                ),
                SpellResolution::HitPointPool { dice } => {
                    format!("weakest first, {dice} hit points")
                }
                SpellResolution::SavingThrow {
                    ability,
                    is_damage_halved_on_success,
                    ..
                } => {
                    let half: &str = if is_damage_halved_on_success {
                        ", half on a success"
                    } else {
                        ""
                    };
                    format!("DC {difficulty_class} {ability} save{half}")
                }
            },
            is_run_by_hand: descriptions.is_empty(),
            effects: descriptions.join(SpellSheet::DESCRIPTION_SEPARATOR),
            is_concentration: spell.duration.is_concentration(),
            repeat: spell.repeat,
            is_castable_in_battle: spell.casting_time != CastingTime::LongerThanATurn,
        }
    }
}
