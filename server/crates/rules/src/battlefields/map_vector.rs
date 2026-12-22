#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapVector {
    x_in_half_feet: i128,
    y_in_half_feet: i128,
}

impl MapVector {
    pub fn new(x_in_half_feet: i64, y_in_half_feet: i64) -> MapVector {
        MapVector {
            x_in_half_feet: i128::from(x_in_half_feet),
            y_in_half_feet: i128::from(y_in_half_feet),
        }
    }

    pub fn is_zero(&self) -> bool {
        self.x_in_half_feet == 0 && self.y_in_half_feet == 0
    }

    pub fn longest_axis_length(&self) -> i128 {
        self.x_in_half_feet.abs().max(self.y_in_half_feet.abs())
    }

    pub fn squared_length(&self) -> i128 {
        self.dot_product(*self)
    }

    pub fn dot_product(&self, other: MapVector) -> i128 {
        self.x_in_half_feet * other.x_in_half_feet + self.y_in_half_feet * other.y_in_half_feet
    }

    pub fn cross_product(&self, other: MapVector) -> i128 {
        self.x_in_half_feet * other.y_in_half_feet - self.y_in_half_feet * other.x_in_half_feet
    }
}
