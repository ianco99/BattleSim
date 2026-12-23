use content::ManualFeature;
use serde::Serialize;
use ts_rs::TS;

use crate::sheets::StatBlockSheet;

#[derive(Default, Serialize, TS)]
#[ts(export)]
pub struct HomebrewMonsterPreview {
    pub sheet: Option<StatBlockSheet>,
    pub manual_features: Vec<ManualFeature>,
    pub problem: Option<String>,
}
