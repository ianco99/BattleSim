use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::accounts::UserID;
use crate::tables::StrokePoint;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Pointer {
    Ping { point: StrokePoint },
    Ruler { points: Vec<StrokePoint> },
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct SharedPointer {
    pub user_id: UserID,
    pub username: String,
    pub pointer: Pointer,
}

impl Pointer {
    const MAXIMUM_POINTS: usize = 30;

    pub fn is_valid(&self) -> bool {
        match self {
            Pointer::Ping { point } => point.is_near_a_battlefield(),
            Pointer::Ruler { points } => {
                points.len() <= Pointer::MAXIMUM_POINTS
                    && points.iter().all(StrokePoint::is_near_a_battlefield)
            }
        }
    }
}
