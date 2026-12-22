use thiserror::Error;

use crate::battlefields::Position;

#[derive(Clone, Copy, Debug, Error, PartialEq, Eq)]
pub enum PositionError {
    #[error("{position} is outside the battlefield")]
    OutsideBattlefield { position: Position },
    #[error("{position} is not on a grid cell; grid positions are multiples of 5 feet")]
    NotOnGrid { position: Position },
}
