use crate::battlefields::{Battlefield, MapPoint, OccupiedSpace, Position, PositionError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SketchBattlefield {
    width_in_feet: u32,
    height_in_feet: u32,
}

impl SketchBattlefield {
    pub const STEP_LENGTH_IN_FEET: u32 = 5;

    pub fn new(width_in_feet: u32, height_in_feet: u32) -> SketchBattlefield {
        SketchBattlefield {
            width_in_feet,
            height_in_feet,
        }
    }

    pub fn width_in_feet(&self) -> u32 {
        self.width_in_feet
    }

    pub fn height_in_feet(&self) -> u32 {
        self.height_in_feet
    }

    fn beyond_the_smallest_side(first: OccupiedSpace, second: OccupiedSpace) -> u32 {
        (first.side_in_feet() + second.side_in_feet()) / 2 - OccupiedSpace::SMALLEST_SIDE_IN_FEET
    }

    fn coordinate_moved_away(origin: u32, start: u32, distance_in_feet: u32) -> u32 {
        let offset: u64 = u64::from(start.abs_diff(origin));
        let step_length: u64 = u64::from(SketchBattlefield::STEP_LENGTH_IN_FEET);
        let doubled_distance: u64 = u64::from(distance_in_feet) * 2;
        let rounded_step: u64 =
            (offset * step_length * 2 + u64::from(distance_in_feet)) / doubled_distance;
        let step_in_feet: u32 = u32::try_from(rounded_step).unwrap_or(0);
        if start < origin {
            start.saturating_sub(step_in_feet)
        } else {
            start.saturating_add(step_in_feet)
        }
    }

    fn rounded_square_root(value: u64) -> u64 {
        let floor_root: u64 = value.isqrt();
        if value - floor_root * floor_root > floor_root {
            floor_root + 1
        } else {
            floor_root
        }
    }
}

impl Battlefield for SketchBattlefield {
    fn distance_in_feet(&self, from: Position, to: Position) -> u32 {
        let horizontal_distance: u64 = u64::from(from.horizontal_distance_to(to));
        let vertical_distance: u64 = u64::from(from.vertical_distance_to(to));
        let squared_distance: u64 = (horizontal_distance * horizontal_distance)
            .saturating_add(vertical_distance * vertical_distance);
        u32::try_from(SketchBattlefield::rounded_square_root(squared_distance)).unwrap_or(u32::MAX)
    }

    fn distance_between_spaces(&self, first: OccupiedSpace, second: OccupiedSpace) -> u32 {
        self.distance_in_feet(first.position(), second.position())
            .saturating_sub(SketchBattlefield::beyond_the_smallest_side(first, second))
    }

    fn step_away_from(&self, origin: OccupiedSpace, space: OccupiedSpace) -> Position {
        let distance_in_feet: u32 = self.distance_in_feet(origin.position(), space.position());
        if distance_in_feet == 0 {
            return space.position();
        }
        Position::new(
            SketchBattlefield::coordinate_moved_away(
                origin.position().x_in_feet,
                space.position().x_in_feet,
                distance_in_feet,
            ),
            SketchBattlefield::coordinate_moved_away(
                origin.position().y_in_feet,
                space.position().y_in_feet,
                distance_in_feet,
            ),
        )
    }

    fn positions_next_to(&self, space: OccupiedSpace, newcomer_side_in_feet: u32) -> Vec<Position> {
        let newcomer: OccupiedSpace = OccupiedSpace::new(space.position(), newcomer_side_in_feet);
        let distance_in_feet: u32 = OccupiedSpace::SMALLEST_SIDE_IN_FEET
            + SketchBattlefield::beyond_the_smallest_side(space, newcomer);
        let center: Position = space.position();
        let columns: [Option<u32>; 3] = [
            Some(center.x_in_feet),
            Some(center.x_in_feet.saturating_add(distance_in_feet)),
            center.x_in_feet.checked_sub(distance_in_feet),
        ];
        let rows: [Option<u32>; 3] = [
            Some(center.y_in_feet),
            Some(center.y_in_feet.saturating_add(distance_in_feet)),
            center.y_in_feet.checked_sub(distance_in_feet),
        ];

        let mut positions: Vec<Position> = Vec::new();
        for column in columns.into_iter().flatten() {
            for row in rows.into_iter().flatten() {
                let position: Position = Position::new(column, row);
                if position != center {
                    positions.push(position);
                }
            }
        }
        positions
    }

    fn steps_between(&self, from: Position, to: Position) -> Vec<Position> {
        let step_count: u32 = self
            .distance_in_feet(from, to)
            .div_ceil(SketchBattlefield::STEP_LENGTH_IN_FEET);

        let mut steps: Vec<Position> = Vec::new();
        for step_index in 1..=step_count {
            steps.push(from.interpolated_toward(to, step_index, step_count));
        }
        steps
    }

    fn check_position(&self, position: Position) -> Result<(), PositionError> {
        if position.x_in_feet > self.width_in_feet || position.y_in_feet > self.height_in_feet {
            return Err(PositionError::OutsideBattlefield { position });
        }

        Ok(())
    }

    fn check_space(&self, space: OccupiedSpace) -> Result<(), PositionError> {
        self.check_position(space.position())
    }

    fn middle_of_space(&self, position: Position) -> MapPoint {
        MapPoint::at(position)
    }

    fn points_in_space(&self, space: OccupiedSpace) -> Vec<MapPoint> {
        let points_per_side: i64 =
            i64::from(space.side_in_feet() / OccupiedSpace::SMALLEST_SIDE_IN_FEET);
        let half_spacing_in_half_feet: i64 = i64::from(OccupiedSpace::SMALLEST_SIDE_IN_FEET);
        let center: MapPoint = MapPoint::at(space.position());
        let mut points: Vec<MapPoint> = Vec::new();
        for column in 0..points_per_side {
            for row in 0..points_per_side {
                points.push(center.offset_by(
                    (column * 2 + 1 - points_per_side) * half_spacing_in_half_feet,
                    (row * 2 + 1 - points_per_side) * half_spacing_in_half_feet,
                ));
            }
        }
        points
    }

    fn distance_to_point_in_feet(&self, from: OccupiedSpace, point: Position) -> u32 {
        let point_space: OccupiedSpace =
            OccupiedSpace::new(point, OccupiedSpace::SMALLEST_SIDE_IN_FEET);
        self.distance_between_spaces(from, point_space)
    }

    fn check_point(&self, point: Position) -> Result<(), PositionError> {
        self.check_position(point)
    }
}
