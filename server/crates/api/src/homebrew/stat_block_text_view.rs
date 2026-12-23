use content::monsters::MonsterDefinition;
use rules::rulesets::Edition;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct StatBlockTextDraft {
    pub edition: Edition,
    pub text: String,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct StatBlockTextView {
    pub definition: MonsterDefinition,
    pub missing_parts: Vec<String>,
}
