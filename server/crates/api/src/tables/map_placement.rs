use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::tables::TableProblem;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MapPlacement {
    pub image_id: String,
    pub left_in_feet: f64,
    pub top_in_feet: f64,
    pub width_in_feet: f64,
    pub height_in_feet: f64,
}

impl MapPlacement {
    const IMAGE_ID_LENGTH: usize = 64;
    const LARGEST_OFFSET_IN_FEET: f64 = 10_000.0;
    const SMALLEST_SIDE_IN_FEET: f64 = 1.0;
    const LARGEST_SIDE_IN_FEET: f64 = 20_000.0;

    pub fn check(&self) -> Result<(), TableProblem> {
        let has_valid_image_id: bool = self.image_id.len() == MapPlacement::IMAGE_ID_LENGTH
            && self
                .image_id
                .bytes()
                .all(|letter: u8| letter.is_ascii_hexdigit());
        let offsets = -MapPlacement::LARGEST_OFFSET_IN_FEET..=MapPlacement::LARGEST_OFFSET_IN_FEET;
        let sides = MapPlacement::SMALLEST_SIDE_IN_FEET..=MapPlacement::LARGEST_SIDE_IN_FEET;
        if has_valid_image_id
            && offsets.contains(&self.left_in_feet)
            && offsets.contains(&self.top_in_feet)
            && sides.contains(&self.width_in_feet)
            && sides.contains(&self.height_in_feet)
        {
            return Ok(());
        }
        Err(TableProblem::InvalidMapPlacement)
    }
}
