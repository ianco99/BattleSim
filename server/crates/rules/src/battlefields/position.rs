use std::cmp::Ordering;
use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
pub struct Position {
    pub x_in_feet: u32,
    pub y_in_feet: u32,
}

impl Position {
    pub fn new(x_in_feet: u32, y_in_feet: u32) -> Position {
        Position {
            x_in_feet,
            y_in_feet,
        }
    }

    pub fn horizontal_distance_to(&self, other: Position) -> u32 {
        self.x_in_feet.abs_diff(other.x_in_feet)
    }

    pub fn vertical_distance_to(&self, other: Position) -> u32 {
        self.y_in_feet.abs_diff(other.y_in_feet)
    }

    pub fn pushed_away_from(&self, origin: Position, distance_in_feet: u32) -> Position {
        Position {
            x_in_feet: Position::push_axis(origin.x_in_feet, self.x_in_feet, distance_in_feet),
            y_in_feet: Position::push_axis(origin.y_in_feet, self.y_in_feet, distance_in_feet),
        }
    }

    fn push_axis(origin: u32, start: u32, distance_in_feet: u32) -> u32 {
        match start.cmp(&origin) {
            Ordering::Less => start.saturating_sub(distance_in_feet),
            Ordering::Equal => start,
            Ordering::Greater => start.saturating_add(distance_in_feet),
        }
    }

    pub fn interpolated_toward(
        &self,
        destination: Position,
        step_index: u32,
        step_count: u32,
    ) -> Position {
        if step_count == 0 {
            return *self;
        }

        Position {
            x_in_feet: Position::interpolate_axis(
                self.x_in_feet,
                destination.x_in_feet,
                step_index,
                step_count,
            ),
            y_in_feet: Position::interpolate_axis(
                self.y_in_feet,
                destination.y_in_feet,
                step_index,
                step_count,
            ),
        }
    }

    fn interpolate_axis(start: u32, end: u32, step_index: u32, step_count: u32) -> u32 {
        let whole_distance: u32 = start.abs_diff(end);
        let clamped_step_index: u32 = step_index.min(step_count);
        let doubled_travelled_distance: u64 =
            u64::from(whole_distance) * u64::from(clamped_step_index) * 2 + u64::from(step_count);
        let rounded_travelled_distance: u64 =
            doubled_travelled_distance / (u64::from(step_count) * 2);
        let travelled_distance: u32 =
            u32::try_from(rounded_travelled_distance).unwrap_or(whole_distance);

        if end >= start {
            start + travelled_distance
        } else {
            start - travelled_distance
        }
    }
}

impl fmt::Display for Position {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "({} ft, {} ft)", self.x_in_feet, self.y_in_feet)
    }
}
