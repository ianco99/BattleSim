use crate::battlefields::{Position, PositionError};

pub trait Battlefield: Send {
    fn distance_in_feet(&self, from: Position, to: Position) -> u32;

    fn steps_between(&self, from: Position, to: Position) -> Vec<Position>;

    fn check_position(&self, position: Position) -> Result<(), PositionError>;
}
