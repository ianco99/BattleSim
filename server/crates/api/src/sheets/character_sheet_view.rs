use content::characters::{CharacterFeature, CharacterSheet};
use serde::Serialize;
use ts_rs::TS;

use crate::sheets::StatBlockSheet;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct CharacterSheetView {
    pub stat_block: StatBlockSheet,
    pub features: Vec<CharacterFeature>,
}

impl CharacterSheetView {
    pub fn create(character_sheet: &CharacterSheet) -> CharacterSheetView {
        CharacterSheetView {
            stat_block: StatBlockSheet::create(&character_sheet.stat_block),
            features: character_sheet.features.clone(),
        }
    }
}
