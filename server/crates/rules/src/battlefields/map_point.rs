use serde::{Deserialize, Serialize};

use crate::battlefields::{MapVector, Position};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapPoint {
    x_in_half_feet: i64,
    y_in_half_feet: i64,
}

impl MapPoint {
    pub const HALF_FEET_PER_FOOT: i64 = 2;

    pub fn at(position: Position) -> MapPoint {
        MapPoint {
            x_in_half_feet: i64::from(position.x_in_feet) * MapPoint::HALF_FEET_PER_FOOT,
            y_in_half_feet: i64::from(position.y_in_feet) * MapPoint::HALF_FEET_PER_FOOT,
        }
    }

    pub fn middle_of_square(corner: Position, side_in_feet: u32) -> MapPoint {
        let corner_point: MapPoint = MapPoint::at(corner);
        let half_side_in_half_feet: i64 = i64::from(side_in_feet);
        MapPoint {
            x_in_half_feet: corner_point.x_in_half_feet + half_side_in_half_feet,
            y_in_half_feet: corner_point.y_in_half_feet + half_side_in_half_feet,
        }
    }

    pub fn offset_by(&self, x_in_half_feet: i64, y_in_half_feet: i64) -> MapPoint {
        MapPoint {
            x_in_half_feet: self.x_in_half_feet + x_in_half_feet,
            y_in_half_feet: self.y_in_half_feet + y_in_half_feet,
        }
    }

    pub fn vector_to(&self, other: MapPoint) -> MapVector {
        MapVector::new(
            other.x_in_half_feet - self.x_in_half_feet,
            other.y_in_half_feet - self.y_in_half_feet,
        )
    }
}
