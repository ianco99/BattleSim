use crate::battlefields::{Battlefield, MapPoint, Position, PositionError};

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

    fn middle_of_space(&self, position: Position) -> MapPoint {
        MapPoint::at(position)
    }

    fn distance_to_point_in_feet(&self, from: Position, point: Position) -> u32 {
        self.distance_in_feet(from, point)
    }

    fn check_point(&self, point: Position) -> Result<(), PositionError> {
        self.check_position(point)
    }
}
