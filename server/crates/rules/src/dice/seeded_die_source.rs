use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::dice::DieSource;

pub struct SeededDieSource {
    random_number_generator: ChaCha8Rng,
}

impl SeededDieSource {
    pub fn new(seed: u64) -> SeededDieSource {
        SeededDieSource {
            random_number_generator: ChaCha8Rng::seed_from_u64(seed),
        }
    }
}

impl DieSource for SeededDieSource {
    fn roll_die(&mut self, die_sides: u32) -> u32 {
        self.random_number_generator.random_range(1..=die_sides)
    }
}
