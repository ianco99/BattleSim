use content::characters::CharacterChoices;
use rules::rulesets::Edition;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::characters::CharacterID;

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct CharacterDraft {
    pub edition: Edition,
    pub choices: CharacterChoices,
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(export)]
pub struct CharacterView {
    pub id: CharacterID,
    pub edition: Edition,
    pub name: String,
    pub choices: CharacterChoices,
}
