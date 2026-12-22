use crate::battlefields::{MapPoint, Position, PositionError};

pub trait Battlefield: Send + Sync {
    fn distance_in_feet(&self, from: Position, to: Position) -> u32;

    fn steps_between(&self, from: Position, to: Position) -> Vec<Position>;

    fn check_position(&self, position: Position) -> Result<(), PositionError>;

    fn middle_of_space(&self, position: Position) -> MapPoint;

    fn distance_to_point_in_feet(&self, from: Position, point: Position) -> u32;

    fn check_point(&self, point: Position) -> Result<(), PositionError>;
}
