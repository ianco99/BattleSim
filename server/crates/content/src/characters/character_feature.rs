use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CharacterFeature {
    pub display_name: String,
    pub summary: String,
    pub manual_part: Option<String>,
    pub is_run_by_hand: bool,
}
