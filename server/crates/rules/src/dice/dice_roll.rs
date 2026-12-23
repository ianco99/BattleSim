use std::fmt;

use serde::{Deserialize, Serialize};

use crate::dice::DiceExpression;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
pub struct DiceRoll {
    expression: DiceExpression,
    die_results: Vec<u32>,
}

impl DiceRoll {
    pub fn new(expression: DiceExpression, die_results: Vec<u32>) -> DiceRoll {
        DiceRoll {
            expression,
            die_results,
        }
    }

    pub fn expression(&self) -> DiceExpression {
        self.expression
    }

    pub fn die_results(&self) -> &[u32] {
        &self.die_results
    }

    pub fn total(&self) -> i64 {
        let mut total: i64 = self.expression.flat_modifier();
        for die_result in &self.die_results {
            total += i64::from(*die_result);
        }
        total
    }

    pub fn total_at_least_zero(&self) -> u32 {
        let total_at_least_zero: i64 = self.total().max(0);
        u32::try_from(total_at_least_zero).unwrap_or(u32::MAX)
    }
}

impl fmt::Display for DiceRoll {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.expression)?;
        if self.die_results.is_empty() {
            return Ok(());
        }

        write!(formatter, ":")?;
        for (die_index, die_result) in self.die_results.iter().enumerate() {
            if die_index > 0 {
                write!(formatter, ",")?;
            }
            write!(formatter, " {die_result}")?;
        }

        Ok(())
    }
}
