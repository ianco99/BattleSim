use crate::battlefields::{AreaShape, MapPoint, MapVector};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AreaOfEffect {
    shape: AreaShape,
    origin: MapPoint,
    aim: MapVector,
}

impl AreaOfEffect {
    pub fn new(shape: AreaShape, origin: MapPoint, aimed_at: MapPoint) -> AreaOfEffect {
        AreaOfEffect {
            shape,
            origin,
            aim: origin.vector_to(aimed_at),
        }
    }

    pub fn covers(&self, point: MapPoint) -> bool {
        let offset: MapVector = self.origin.vector_to(point);
        match self.shape {
            AreaShape::Sphere { radius_in_feet } | AreaShape::Emanation { radius_in_feet } => {
                offset.squared_length() <= AreaOfEffect::squared_in_half_feet(radius_in_feet)
            }
            AreaShape::Square { side_in_feet } => {
                offset.longest_axis_length() * 2 <= AreaOfEffect::in_half_feet(side_in_feet)
            }
            AreaShape::Cube { side_in_feet } => {
                self.is_ahead_within(offset, side_in_feet)
                    && self.is_inside_line_sides(offset, side_in_feet)
            }
            AreaShape::Cone { length_in_feet } => {
                self.is_ahead_within(offset, length_in_feet) && self.is_inside_cone_sides(offset)
            }
            AreaShape::Line {
                length_in_feet,
                width_in_feet,
            } => {
                self.is_ahead_within(offset, length_in_feet)
                    && self.is_inside_line_sides(offset, width_in_feet)
            }
            AreaShape::Wall {
                length_in_feet,
                width_in_feet,
            } => {
                self.is_along_wall(offset, length_in_feet)
                    && self.is_inside_line_sides(offset, width_in_feet)
            }
        }
    }

    fn is_ahead_within(&self, offset: MapVector, length_in_feet: u32) -> bool {
        let distance_ahead: i128 = self.aim.dot_product(offset);
        distance_ahead > 0
            && distance_ahead * distance_ahead
                <= AreaOfEffect::squared_in_half_feet(length_in_feet) * self.aim.squared_length()
    }

    fn is_along_wall(&self, offset: MapVector, length_in_feet: u32) -> bool {
        let distance_ahead: i128 = self.aim.dot_product(offset);
        distance_ahead >= 0
            && distance_ahead * distance_ahead
                < AreaOfEffect::squared_in_half_feet(length_in_feet) * self.aim.squared_length()
    }

    fn is_inside_cone_sides(&self, offset: MapVector) -> bool {
        let distance_ahead: i128 = self.aim.dot_product(offset);
        let doubled_distance_aside: i128 = self.aim.cross_product(offset).abs() * 2;
        doubled_distance_aside <= distance_ahead
    }

    fn is_inside_line_sides(&self, offset: MapVector, width_in_feet: u32) -> bool {
        let doubled_distance_aside: i128 = self.aim.cross_product(offset).abs() * 2;
        doubled_distance_aside * doubled_distance_aside
            <= AreaOfEffect::squared_in_half_feet(width_in_feet) * self.aim.squared_length()
    }

    fn squared_in_half_feet(distance_in_feet: u32) -> i128 {
        let distance_in_half_feet: i128 = AreaOfEffect::in_half_feet(distance_in_feet);
        distance_in_half_feet * distance_in_half_feet
    }

    fn in_half_feet(distance_in_feet: u32) -> i128 {
        i128::from(distance_in_feet) * i128::from(MapPoint::HALF_FEET_PER_FOOT)
    }
}
