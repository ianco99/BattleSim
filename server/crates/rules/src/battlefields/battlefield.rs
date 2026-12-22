use crate::battlefields::{MapPoint, OccupiedSpace, Position, PositionError};

pub trait Battlefield: Send + Sync {
    fn distance_in_feet(&self, from: Position, to: Position) -> u32;

    fn distance_between_spaces(&self, first: OccupiedSpace, second: OccupiedSpace) -> u32;

    fn steps_between(&self, from: Position, to: Position) -> Vec<Position>;

    fn step_away_from(&self, origin: OccupiedSpace, space: OccupiedSpace) -> Position;

    fn positions_next_to(&self, space: OccupiedSpace, newcomer_side_in_feet: u32) -> Vec<Position>;

    fn check_position(&self, position: Position) -> Result<(), PositionError>;

    fn check_space(&self, space: OccupiedSpace) -> Result<(), PositionError>;

    fn middle_of_space(&self, position: Position) -> MapPoint;

    fn points_in_space(&self, space: OccupiedSpace) -> Vec<MapPoint>;

    fn distance_to_point_in_feet(&self, from: OccupiedSpace, point: Position) -> u32;

    fn check_point(&self, point: Position) -> Result<(), PositionError>;

    fn is_overlapping(&self, first: OccupiedSpace, second: OccupiedSpace) -> bool {
        self.distance_between_spaces(first, second) < OccupiedSpace::SMALLEST_SIDE_IN_FEET
    }

    fn point_nearest_to(&self, space: OccupiedSpace, target: MapPoint) -> MapPoint {
        let mut nearest_point: MapPoint = self.middle_of_space(space.position());
        for point in self.points_in_space(space) {
            if point.vector_to(target).squared_length()
                < nearest_point.vector_to(target).squared_length()
            {
                nearest_point = point;
            }
        }
        nearest_point
    }
}
