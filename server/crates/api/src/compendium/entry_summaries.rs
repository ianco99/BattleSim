use content::characters::{
    BackgroundDefinition, ClassDefinition, FeatureDefinition, SpeciesDefinition,
};
use rules::combatants::{Ability, CreatureSize};
use serde::Serialize;
use ts_rs::TS;

#[derive(Serialize, TS)]
#[ts(export)]
pub struct FeatureSummary {
    pub display_name: String,
    pub level: u32,
    pub subclass_name: Option<String>,
    pub summary: String,
    pub is_run_by_hand: bool,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct ClassSummary {
    pub id: String,
    pub display_name: String,
    pub subclass_name: String,
    pub hit_die: u32,
    pub saving_throw_proficiencies: Vec<Ability>,
    pub spellcasting_ability: Option<Ability>,
    pub features: Vec<FeatureSummary>,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct SpeciesSummary {
    pub id: String,
    pub display_name: String,
    pub size: CreatureSize,
    pub speed_in_feet: u32,
    pub features: Vec<FeatureSummary>,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct BackgroundSummary {
    pub id: String,
    pub display_name: String,
    pub features: Vec<FeatureSummary>,
}

impl FeatureSummary {
    fn all_of(features: &[FeatureDefinition]) -> Vec<FeatureSummary> {
        let mut feature_summaries: Vec<FeatureSummary> = Vec::new();
        for feature in features {
            feature_summaries.push(FeatureSummary {
                display_name: feature.display_name.clone(),
                level: feature.level,
                subclass_name: feature.subclass_name.clone(),
                summary: feature.summary.clone(),
                is_run_by_hand: feature.grants.is_empty() && feature.options.is_none(),
            });
        }
        feature_summaries
    }
}

impl ClassSummary {
    pub fn create(class: &ClassDefinition) -> ClassSummary {
        ClassSummary {
            id: class.id.clone(),
            display_name: class.display_name.clone(),
            subclass_name: class.subclass_name.clone(),
            hit_die: class.hit_die,
            saving_throw_proficiencies: class.saving_throw_proficiencies.clone(),
            spellcasting_ability: class.spellcasting_ability(),
            features: FeatureSummary::all_of(&class.features),
        }
    }
}

impl SpeciesSummary {
    pub fn create(species: &SpeciesDefinition) -> SpeciesSummary {
        SpeciesSummary {
            id: species.id.clone(),
            display_name: species.display_name.clone(),
            size: species.size,
            speed_in_feet: species.speed_in_feet,
            features: FeatureSummary::all_of(&species.features),
        }
    }
}

impl BackgroundSummary {
    pub fn create(background: &BackgroundDefinition) -> BackgroundSummary {
        BackgroundSummary {
            id: background.id.clone(),
            display_name: background.display_name.clone(),
            features: FeatureSummary::all_of(&background.features),
        }
    }
}
