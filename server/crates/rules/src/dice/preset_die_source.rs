use std::collections::VecDeque;

use crate::dice::DieSource;

pub struct PresetDieSource {
    upcoming_die_results: VecDeque<u32>,
}

impl PresetDieSource {
    pub fn new(die_results: Vec<u32>) -> PresetDieSource {
        PresetDieSource {
            upcoming_die_results: VecDeque::from(die_results),
        }
    }

    pub fn remaining_die_results(&self) -> usize {
        self.upcoming_die_results.len()
    }
}

impl DieSource for PresetDieSource {
    fn roll_die(&mut self, die_sides: u32) -> u32 {
        let die_result: u32 = match self.upcoming_die_results.pop_front() {
            Some(die_result) => die_result,
            None => panic!("PresetDieSource ran out of results while rolling a d{die_sides}"),
        };

        if !(1..=die_sides).contains(&die_result) {
            panic!("PresetDieSource result {die_result} is not a valid d{die_sides} roll");
        }

        die_result
    }
}
