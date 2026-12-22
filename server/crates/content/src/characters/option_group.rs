use serde::Serialize;

use crate::characters::OfferedOption;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
pub struct OptionGroup {
    pub feature_name: String,
    pub allowed_count: u32,
    pub chosen_count: u32,
    pub choices: Vec<OfferedOption>,
}
