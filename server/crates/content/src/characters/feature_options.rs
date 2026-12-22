use serde::Deserialize;

use crate::characters::FeatureOption;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeatureOptions {
    pub count_formula: String,
    pub choices: Vec<FeatureOption>,
}
