use std::sync::Arc;

use crate::tables::{RoomTable, Stroke, StrokeDraft, TableChange, TableProblem};

impl RoomTable {
    const MAXIMUM_STROKES: usize = 1500;

    pub(super) fn draw_stroke(
        &mut self,
        shape: StrokeDraft,
    ) -> Result<Vec<TableChange>, TableProblem> {
        shape.check()?;
        if self.strokes.len() >= RoomTable::MAXIMUM_STROKES {
            return Err(TableProblem::TooManyStrokes {
                maximum_count: RoomTable::MAXIMUM_STROKES,
            });
        }
        let stroke_id: u32 = match self.strokes.last() {
            Some(last_stroke) => last_stroke.stroke_id + 1,
            None => 0,
        };
        self.strokes.push(Arc::new(Stroke { stroke_id, shape }));
        Ok(vec![TableChange::StrokeDrawn { stroke_id }])
    }

    pub(super) fn erase_strokes(
        &mut self,
        stroke_ids: Vec<u32>,
    ) -> Result<Vec<TableChange>, TableProblem> {
        self.strokes
            .retain(|stroke: &Arc<Stroke>| !stroke_ids.contains(&stroke.stroke_id));
        Ok(vec![TableChange::StrokesErased { stroke_ids }])
    }
}
