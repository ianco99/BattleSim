use content::spells::SpellDefinition;
use serde::Serialize;
use ts_rs::TS;

use crate::sheets::SpellSheet;

#[derive(Serialize, TS)]
#[ts(export)]
pub struct SpellSummary {
    pub id: String,
    pub display_name: String,
    pub level: u32,
    pub school: String,
    pub class_ids: Vec<String>,
    pub casting_time: String,
    pub range: String,
    pub components: String,
    pub is_concentration: bool,
    pub is_run_by_hand: bool,
    pub manual_part: String,
    pub description: String,
}

impl SpellSummary {
    const COMPONENT_SEPARATOR: &'static str = ", ";
    const NOTE_SEPARATOR: &'static str = " ";

    pub fn create(spell: &SpellDefinition) -> SpellSummary {
        let mut manual_notes: Vec<String> = Vec::new();
        for manual_feature in &spell.manual_features {
            manual_notes.push(manual_feature.summary.clone());
        }
        SpellSummary {
            id: spell.id.clone(),
            display_name: spell.display_name.clone(),
            level: spell.level,
            school: format!("{:?}", spell.school),
            class_ids: spell.class_ids.clone(),
            casting_time: SpellSheet::describe_casting_time(spell.casting_time).to_string(),
            range: spell.range.to_string(),
            components: SpellSummary::describe_components(spell),
            is_concentration: spell.duration.is_concentration(),
            is_run_by_hand: spell.does_nothing(),
            manual_part: manual_notes.join(SpellSummary::NOTE_SEPARATOR),
            description: spell.description.clone(),
        }
    }

    fn describe_components(spell: &SpellDefinition) -> String {
        let mut components: Vec<String> = Vec::new();
        if spell.components.is_verbal {
            components.push(String::from("V"));
        }
        if spell.components.is_somatic {
            components.push(String::from("S"));
        }
        if let Some(material) = &spell.components.material {
            components.push(format!("M ({material})"));
        }
        components.join(SpellSummary::COMPONENT_SEPARATOR)
    }
}
