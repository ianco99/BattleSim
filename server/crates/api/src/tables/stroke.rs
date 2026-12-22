use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::tables::TableProblem;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum StrokeKind {
    Freehand,
    Line,
    Rectangle,
    Ellipse,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StrokePoint {
    pub x_in_feet: f64,
    pub y_in_feet: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StrokeDraft {
    pub kind: StrokeKind,
    pub color: String,
    pub width_in_feet: f64,
    pub is_filled: bool,
    pub points: Vec<StrokePoint>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Stroke {
    pub stroke_id: u32,
    pub shape: StrokeDraft,
}

impl StrokeDraft {
    const MAXIMUM_POINTS: usize = 1500;
    const COLOR_LENGTH: usize = 7;
    const COLOR_MARK: char = '#';
    const WIDEST_IN_FEET: f64 = 20.0;
    const FARTHEST_IN_FEET: f64 = 1000.0;

    pub fn check(&self) -> Result<(), TableProblem> {
        let has_valid_color: bool = self.color.len() == StrokeDraft::COLOR_LENGTH
            && self
                .color
                .strip_prefix(StrokeDraft::COLOR_MARK)
                .is_some_and(|digits: &str| {
                    digits.bytes().all(|digit: u8| digit.is_ascii_hexdigit())
                });
        let has_valid_width: bool =
            self.width_in_feet > 0.0 && self.width_in_feet <= StrokeDraft::WIDEST_IN_FEET;
        let has_valid_length: bool =
            !self.points.is_empty() && self.points.len() <= StrokeDraft::MAXIMUM_POINTS;
        if !has_valid_color || !has_valid_width || !has_valid_length {
            return Err(TableProblem::InvalidStroke);
        }

        let coordinates = -StrokeDraft::FARTHEST_IN_FEET..=StrokeDraft::FARTHEST_IN_FEET;
        for point in &self.points {
            if !coordinates.contains(&point.x_in_feet) || !coordinates.contains(&point.y_in_feet) {
                return Err(TableProblem::InvalidStroke);
            }
        }
        Ok(())
    }
}
