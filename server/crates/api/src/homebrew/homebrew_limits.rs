use content::monsters::MonsterDefinition;
use rules::dice::DiceExpression;
use serde_json::Value;

use crate::homebrew::HomebrewProblem;

pub struct HomebrewLimits {
    most_attacks_at_once: i64,
}

impl HomebrewLimits {
    const MAXIMUM_SIZE_IN_BYTES: usize = 64 * 1024;
    const MAXIMUM_ENTRIES: usize = 60;
    const HIGHEST_NUMBER: i64 = 10_000;
    const LONGEST_DISTANCE_IN_FEET: i64 = 1_000;
    const MOST_ATTACKS_AT_ONCE: i64 = 20;
    const MOST_DICE: u32 = 100;
    const MOST_DIE_SIDES: u32 = 1_000;
    const COUNT_FIELD: &str = "count";
    const DICE_FIELD: &str = "dice";
    const DISTANCE_SUFFIX: &str = "in_feet";
    const REPEATING_FIELDS: [&str; 3] = ["multiattack", "grant_attacks", "creatures"];

    pub fn check(monster: &MonsterDefinition) -> Result<(), HomebrewProblem> {
        let definition: Value =
            serde_json::to_value(monster).map_err(|error: serde_json::Error| {
                HomebrewProblem::Unreadable {
                    reason: error.to_string(),
                }
            })?;
        let size_in_bytes: usize = definition.to_string().len();
        if size_in_bytes > HomebrewLimits::MAXIMUM_SIZE_IN_BYTES {
            return Err(HomebrewProblem::TooLong {
                size_in_bytes,
                maximum_size_in_bytes: HomebrewLimits::MAXIMUM_SIZE_IN_BYTES,
            });
        }
        let outside_attacks: HomebrewLimits = HomebrewLimits {
            most_attacks_at_once: HomebrewLimits::HIGHEST_NUMBER,
        };
        outside_attacks.check_value("monster", &definition)
    }

    fn check_value(&self, field_name: &str, value: &Value) -> Result<(), HomebrewProblem> {
        match value {
            Value::Number(number) => self.check_number(field_name, number.as_i64()),
            Value::String(text) if field_name == HomebrewLimits::DICE_FIELD => {
                HomebrewLimits::check_dice(text)
            }
            Value::Array(entries) => {
                if entries.len() > HomebrewLimits::MAXIMUM_ENTRIES {
                    return Err(HomebrewProblem::TooManyEntries {
                        field_name: field_name.to_string(),
                        count: entries.len(),
                        maximum_count: HomebrewLimits::MAXIMUM_ENTRIES,
                    });
                }
                for entry in entries {
                    self.check_value(field_name, entry)?;
                }
                Ok(())
            }
            Value::Object(fields) => {
                for (inner_field_name, inner_value) in fields {
                    let is_repeating: bool =
                        HomebrewLimits::REPEATING_FIELDS.contains(&inner_field_name.as_str());
                    if is_repeating {
                        HomebrewLimits {
                            most_attacks_at_once: HomebrewLimits::MOST_ATTACKS_AT_ONCE,
                        }
                        .check_value(inner_field_name, inner_value)?;
                    } else {
                        self.check_value(inner_field_name, inner_value)?;
                    }
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn check_number(&self, field_name: &str, number: Option<i64>) -> Result<(), HomebrewProblem> {
        let value: i64 = number.unwrap_or(i64::MAX);
        let mut maximum: i64 = HomebrewLimits::HIGHEST_NUMBER;
        if field_name == HomebrewLimits::COUNT_FIELD {
            maximum = self.most_attacks_at_once;
        } else if field_name.ends_with(HomebrewLimits::DISTANCE_SUFFIX) {
            maximum = HomebrewLimits::LONGEST_DISTANCE_IN_FEET;
        }
        if value > maximum || value < -HomebrewLimits::HIGHEST_NUMBER {
            return Err(HomebrewProblem::NumberTooHigh {
                field_name: field_name.to_string(),
                value,
                maximum,
            });
        }
        Ok(())
    }

    fn check_dice(text: &str) -> Result<(), HomebrewProblem> {
        let is_allowed: bool = match DiceExpression::parse(text) {
            Ok(dice) => {
                dice.dice_count() <= HomebrewLimits::MOST_DICE
                    && dice.die_sides() <= HomebrewLimits::MOST_DIE_SIDES
                    && (-HomebrewLimits::HIGHEST_NUMBER..=HomebrewLimits::HIGHEST_NUMBER)
                        .contains(&dice.flat_modifier())
            }
            Err(_) => false,
        };
        if is_allowed {
            return Ok(());
        }
        Err(HomebrewProblem::TooManyDice {
            dice: text.to_string(),
        })
    }
}
