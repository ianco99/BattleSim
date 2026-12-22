use crate::combatants::SavingThrow;
use crate::conditions::Condition;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActiveCondition {
    condition: Condition,
    last_round: Option<u32>,
    repeated_saving_throw: Option<SavingThrow>,
}

impl ActiveCondition {
    pub(crate) fn new(
        condition: Condition,
        last_round: Option<u32>,
        repeated_saving_throw: Option<SavingThrow>,
    ) -> ActiveCondition {
        ActiveCondition {
            condition,
            last_round,
            repeated_saving_throw,
        }
    }

    pub fn condition(&self) -> Condition {
        self.condition
    }

    pub fn last_round(&self) -> Option<u32> {
        self.last_round
    }

    pub fn repeated_saving_throw(&self) -> Option<SavingThrow> {
        self.repeated_saving_throw
    }

    pub fn ends_with_turn_in(&self, round: u32) -> bool {
        match self.last_round {
            Some(last_round) => round >= last_round,
            None => false,
        }
    }
}
