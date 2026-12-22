use rules::combatants::CreatureSize;
use serde::Deserialize;

use crate::characters::FeatureDefinition;
use crate::{ContentEntry, ContentProblem};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpeciesDefinition {
    pub id: String,
    pub display_name: String,
    pub size: CreatureSize,
    pub speed_in_feet: u32,
    pub features: Vec<FeatureDefinition>,
}

impl ContentEntry for SpeciesDefinition {
    const FOLDER_NAME: &'static str = "species";

    fn id(&self) -> &str {
        &self.id
    }

    fn check(&self) -> Result<(), ContentProblem> {
        if self.display_name.trim().is_empty() {
            return Err(ContentProblem::EmptyDisplayName);
        }
        FeatureDefinition::check_all(&self.features, None)
    }
}
