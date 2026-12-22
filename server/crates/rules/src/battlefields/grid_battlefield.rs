use crate::battlefields::{Battlefield, MapPoint, Position, PositionError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridBattlefield {
    column_count: u32,
    row_count: u32,
}

impl GridBattlefield {
    pub const CELL_SIZE_IN_FEET: u32 = 5;
    const HALF_CELL_IN_FEET: u32 = GridBattlefield::CELL_SIZE_IN_FEET / 2;

    pub fn new(column_count: u32, row_count: u32) -> GridBattlefield {
        GridBattlefield {
            column_count,
            row_count,
        }
    }

    pub fn position_of_cell(column: u32, row: u32) -> Position {
        Position::new(
            column.saturating_mul(GridBattlefield::CELL_SIZE_IN_FEET),
            row.saturating_mul(GridBattlefield::CELL_SIZE_IN_FEET),
        )
    }

    pub fn column_count(&self) -> u32 {
        self.column_count
    }

    pub fn row_count(&self) -> u32 {
        self.row_count
    }

    pub fn width_in_feet(&self) -> u32 {
        self.column_count
            .saturating_mul(GridBattlefield::CELL_SIZE_IN_FEET)
    }

    pub fn height_in_feet(&self) -> u32 {
        self.row_count
            .saturating_mul(GridBattlefield::CELL_SIZE_IN_FEET)
    }

    fn nearest_cell_to(position: Position) -> Position {
        Position::new(
            GridBattlefield::nearest_cell_edge(position.x_in_feet),
            GridBattlefield::nearest_cell_edge(position.y_in_feet),
        )
    }

    fn nearest_cell_edge(feet: u32) -> u32 {
        feet.saturating_add(GridBattlefield::HALF_CELL_IN_FEET) / GridBattlefield::CELL_SIZE_IN_FEET
            * GridBattlefield::CELL_SIZE_IN_FEET
    }

    fn check_multiple_of_cell_size(position: Position) -> Result<(), PositionError> {
        let is_on_grid: bool = position
            .x_in_feet
            .is_multiple_of(GridBattlefield::CELL_SIZE_IN_FEET)
            && position
                .y_in_feet
                .is_multiple_of(GridBattlefield::CELL_SIZE_IN_FEET);
        if !is_on_grid {
            return Err(PositionError::NotOnGrid { position });
        }
        Ok(())
    }

    fn distance_from_cell_side_in_feet(cell_start_in_feet: u32, point_in_feet: u32) -> u32 {
        if point_in_feet < cell_start_in_feet {
            return cell_start_in_feet - point_in_feet;
        }
        (point_in_feet - cell_start_in_feet).saturating_sub(GridBattlefield::CELL_SIZE_IN_FEET)
    }
}

impl Battlefield for GridBattlefield {
    fn distance_in_feet(&self, from: Position, to: Position) -> u32 {
        from.horizontal_distance_to(to)
            .max(from.vertical_distance_to(to))
    }

    fn steps_between(&self, from: Position, to: Position) -> Vec<Position> {
        let step_count: u32 = self.distance_in_feet(from, to) / GridBattlefield::CELL_SIZE_IN_FEET;

        let mut steps: Vec<Position> = Vec::new();
        for step_index in 1..=step_count {
            let step: Position = from.interpolated_toward(to, step_index, step_count);
            steps.push(GridBattlefield::nearest_cell_to(step));
        }
        steps
    }

    fn check_position(&self, position: Position) -> Result<(), PositionError> {
        GridBattlefield::check_multiple_of_cell_size(position)?;

        if position.x_in_feet >= self.width_in_feet() || position.y_in_feet >= self.height_in_feet()
        {
            return Err(PositionError::OutsideBattlefield { position });
        }

        Ok(())
    }

    fn middle_of_space(&self, position: Position) -> MapPoint {
        MapPoint::middle_of_square(position, GridBattlefield::CELL_SIZE_IN_FEET)
    }

    fn distance_to_point_in_feet(&self, from: Position, point: Position) -> u32 {
        GridBattlefield::distance_from_cell_side_in_feet(from.x_in_feet, point.x_in_feet).max(
            GridBattlefield::distance_from_cell_side_in_feet(from.y_in_feet, point.y_in_feet),
        )
    }

    fn check_point(&self, point: Position) -> Result<(), PositionError> {
        GridBattlefield::check_multiple_of_cell_size(point)?;

        if point.x_in_feet > self.width_in_feet() || point.y_in_feet > self.height_in_feet() {
            return Err(PositionError::OutsideBattlefield { position: point });
        }

        Ok(())
    }
}
