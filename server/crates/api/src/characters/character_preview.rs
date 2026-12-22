use content::characters::{CharacterAllowances, CharacterProblem, CharacterSheet};
use serde::Serialize;
use ts_rs::TS;

use crate::sheets::CharacterSheetView;

#[derive(Serialize, TS)]
#[ts(export)]
pub struct CharacterPreview {
    pub allowances: CharacterAllowances,
    pub sheet: Option<CharacterSheetView>,
    pub problem: Option<String>,
}

impl CharacterPreview {
    pub fn create(
        allowances: CharacterAllowances,
        outcome: Result<CharacterSheet, CharacterProblem>,
    ) -> CharacterPreview {
        match outcome {
            Ok(character_sheet) => CharacterPreview {
                allowances,
                sheet: Some(CharacterSheetView::create(&character_sheet)),
                problem: None,
            },
            Err(problem) => CharacterPreview {
                allowances,
                sheet: None,
                problem: Some(problem.to_string()),
            },
        }
    }
}
