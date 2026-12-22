use serde::Deserialize;

use crate::characters::FeatureDefinition;
use crate::{ContentEntry, ContentProblem};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackgroundDefinition {
    pub id: String,
    pub display_name: String,
    pub features: Vec<FeatureDefinition>,
}

impl ContentEntry for BackgroundDefinition {
    const FOLDER_NAME: &'static str = "backgrounds";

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
