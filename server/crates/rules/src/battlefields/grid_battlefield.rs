use crate::battlefields::{Battlefield, MapPoint, OccupiedSpace, Position, PositionError};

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

    fn distance_from_side_in_feet(
        space_start_in_feet: u32,
        side_in_feet: u32,
        point_in_feet: u32,
    ) -> u32 {
        if point_in_feet < space_start_in_feet {
            return space_start_in_feet - point_in_feet;
        }
        (point_in_feet - space_start_in_feet).saturating_sub(side_in_feet)
    }

    fn distance_along_axis(
        first_start_in_feet: u32,
        first_side_in_feet: u32,
        second_start_in_feet: u32,
        second_side_in_feet: u32,
    ) -> u32 {
        let first_end_in_feet: u32 = first_start_in_feet.saturating_add(first_side_in_feet);
        let second_end_in_feet: u32 = second_start_in_feet.saturating_add(second_side_in_feet);
        if first_end_in_feet <= second_start_in_feet {
            return second_start_in_feet - first_end_in_feet + GridBattlefield::CELL_SIZE_IN_FEET;
        }
        if second_end_in_feet <= first_start_in_feet {
            return first_start_in_feet - second_end_in_feet + GridBattlefield::CELL_SIZE_IN_FEET;
        }
        0
    }

    fn step_away_along_axis(
        origin_start_in_feet: u32,
        origin_side_in_feet: u32,
        start_in_feet: u32,
        side_in_feet: u32,
    ) -> u32 {
        if start_in_feet.saturating_add(side_in_feet) <= origin_start_in_feet {
            return start_in_feet.saturating_sub(GridBattlefield::CELL_SIZE_IN_FEET);
        }
        if origin_start_in_feet.saturating_add(origin_side_in_feet) <= start_in_feet {
            return start_in_feet.saturating_add(GridBattlefield::CELL_SIZE_IN_FEET);
        }
        start_in_feet
    }

    fn starts_next_to(
        start_in_feet: u32,
        side_in_feet: u32,
        newcomer_side_in_feet: u32,
    ) -> Vec<Option<u32>> {
        let end_in_feet: u32 = start_in_feet.saturating_add(side_in_feet);
        let mut starts: Vec<Option<u32>> = Vec::new();
        for cells_before_end in
            0..=(side_in_feet + newcomer_side_in_feet) / GridBattlefield::CELL_SIZE_IN_FEET
        {
            starts.push(
                end_in_feet.checked_sub(cells_before_end * GridBattlefield::CELL_SIZE_IN_FEET),
            );
        }
        starts
    }
}

impl Battlefield for GridBattlefield {
    fn distance_in_feet(&self, from: Position, to: Position) -> u32 {
        from.horizontal_distance_to(to)
            .max(from.vertical_distance_to(to))
    }

    fn distance_between_spaces(&self, first: OccupiedSpace, second: OccupiedSpace) -> u32 {
        let horizontal_distance: u32 = GridBattlefield::distance_along_axis(
            first.position().x_in_feet,
            first.side_in_feet(),
            second.position().x_in_feet,
            second.side_in_feet(),
        );
        let vertical_distance: u32 = GridBattlefield::distance_along_axis(
            first.position().y_in_feet,
            first.side_in_feet(),
            second.position().y_in_feet,
            second.side_in_feet(),
        );
        horizontal_distance.max(vertical_distance)
    }

    fn step_away_from(&self, origin: OccupiedSpace, space: OccupiedSpace) -> Position {
        Position::new(
            GridBattlefield::step_away_along_axis(
                origin.position().x_in_feet,
                origin.side_in_feet(),
                space.position().x_in_feet,
                space.side_in_feet(),
            ),
            GridBattlefield::step_away_along_axis(
                origin.position().y_in_feet,
                origin.side_in_feet(),
                space.position().y_in_feet,
                space.side_in_feet(),
            ),
        )
    }

    fn positions_next_to(&self, space: OccupiedSpace, newcomer_side_in_feet: u32) -> Vec<Position> {
        let columns: Vec<Option<u32>> = GridBattlefield::starts_next_to(
            space.position().x_in_feet,
            space.side_in_feet(),
            newcomer_side_in_feet,
        );
        let rows: Vec<Option<u32>> = GridBattlefield::starts_next_to(
            space.position().y_in_feet,
            space.side_in_feet(),
            newcomer_side_in_feet,
        );

        let mut positions: Vec<Position> = Vec::new();
        for (column_index, column) in columns.iter().enumerate() {
            for (row_index, row) in rows.iter().enumerate() {
                let is_on_the_ring: bool = column_index == 0
                    || row_index == 0
                    || column_index + 1 == columns.len()
                    || row_index + 1 == rows.len();
                if is_on_the_ring && let (Some(column), Some(row)) = (column, row) {
                    positions.push(Position::new(*column, *row));
                }
            }
        }
        positions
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

    fn check_space(&self, space: OccupiedSpace) -> Result<(), PositionError> {
        let position: Position = space.position();
        GridBattlefield::check_multiple_of_cell_size(position)?;

        let right_edge_in_feet: u32 = position.x_in_feet.saturating_add(space.side_in_feet());
        let lower_edge_in_feet: u32 = position.y_in_feet.saturating_add(space.side_in_feet());
        if right_edge_in_feet > self.width_in_feet() || lower_edge_in_feet > self.height_in_feet() {
            return Err(PositionError::OutsideBattlefield { position });
        }

        Ok(())
    }

    fn middle_of_space(&self, position: Position) -> MapPoint {
        MapPoint::middle_of_square(position, GridBattlefield::CELL_SIZE_IN_FEET)
    }

    fn points_in_space(&self, space: OccupiedSpace) -> Vec<MapPoint> {
        let cells_per_side: u32 = space.side_in_feet() / GridBattlefield::CELL_SIZE_IN_FEET;
        let mut points: Vec<MapPoint> = Vec::new();
        for column in 0..cells_per_side {
            for row in 0..cells_per_side {
                let cell: Position = GridBattlefield::position_of_cell(column, row);
                points.push(self.middle_of_space(Position::new(
                    space.position().x_in_feet.saturating_add(cell.x_in_feet),
                    space.position().y_in_feet.saturating_add(cell.y_in_feet),
                )));
            }
        }
        points
    }

    fn distance_to_point_in_feet(&self, from: OccupiedSpace, point: Position) -> u32 {
        let horizontal_distance: u32 = GridBattlefield::distance_from_side_in_feet(
            from.position().x_in_feet,
            from.side_in_feet(),
            point.x_in_feet,
        );
        let vertical_distance: u32 = GridBattlefield::distance_from_side_in_feet(
            from.position().y_in_feet,
            from.side_in_feet(),
            point.y_in_feet,
        );
        horizontal_distance.max(vertical_distance)
    }

    fn check_point(&self, point: Position) -> Result<(), PositionError> {
        GridBattlefield::check_multiple_of_cell_size(point)?;

        if point.x_in_feet > self.width_in_feet() || point.y_in_feet > self.height_in_feet() {
            return Err(PositionError::OutsideBattlefield { position: point });
        }

        Ok(())
    }
}
