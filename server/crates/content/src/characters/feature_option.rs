use serde::Deserialize;

use crate::characters::GrantTemplate;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeatureOption {
    pub id: String,
    pub display_name: String,
    pub summary: String,
    #[serde(default)]
    pub grants: Vec<GrantTemplate>,
    #[serde(default)]
    pub manual_part: Option<String>,
}
