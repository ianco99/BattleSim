use crate::dice::{
    AdvantageState, D20Roll, DiceExpression, DiceRoll, DieSource, PresetDieSource, SeededDieSource,
};

pub struct DiceRoller {
    die_source: Box<dyn DieSource>,
}

impl DiceRoller {
    pub fn new(die_source: Box<dyn DieSource>) -> DiceRoller {
        DiceRoller { die_source }
    }

    pub fn seeded(seed: u64) -> DiceRoller {
        DiceRoller::new(Box::new(SeededDieSource::new(seed)))
    }

    pub fn preset(die_results: Vec<u32>) -> DiceRoller {
        DiceRoller::new(Box::new(PresetDieSource::new(die_results)))
    }

    pub fn roll(&mut self, expression: DiceExpression) -> DiceRoll {
        let mut die_results: Vec<u32> = Vec::new();
        for _ in 0..expression.dice_count() {
            die_results.push(self.die_source.roll_die(expression.die_sides()));
        }
        DiceRoll::new(expression, die_results)
    }

    pub fn roll_die(&mut self, die_sides: u32) -> u32 {
        self.die_source.roll_die(die_sides)
    }

    pub fn roll_d20(&mut self, advantage_state: AdvantageState) -> D20Roll {
        let first_die_result: u32 = self.die_source.roll_die(D20Roll::DIE_SIDES);
        if advantage_state == AdvantageState::Normal {
            return D20Roll::Normal {
                die_result: first_die_result,
            };
        }

        let second_die_result: u32 = self.die_source.roll_die(D20Roll::DIE_SIDES);
        if advantage_state == AdvantageState::Advantage {
            return D20Roll::Advantage {
                first_die_result,
                second_die_result,
            };
        }

        D20Roll::Disadvantage {
            first_die_result,
            second_die_result,
        }
    }
}
