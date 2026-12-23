use std::fmt;

use serde::{Deserialize, Serialize};

use crate::dice::DiceExpressionError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export, type = "string"))]
#[serde(try_from = "String", into = "String")]
pub struct DiceExpression {
    dice_count: u32,
    die_sides: u32,
    flat_modifier: i64,
}

impl DiceExpression {
    const DIE_MARKER: char = 'd';
    const IMPLICIT_DICE_COUNT: u32 = 1;
    const CRITICAL_HIT_DICE_MULTIPLIER: u32 = 2;

    pub fn of(dice_count: u32, die_sides: u32) -> DiceExpression {
        DiceExpression {
            dice_count,
            die_sides,
            flat_modifier: 0,
        }
    }

    pub fn flat(amount: i64) -> DiceExpression {
        DiceExpression {
            dice_count: 0,
            die_sides: 0,
            flat_modifier: amount,
        }
    }

    pub fn parse(text: &str) -> Result<DiceExpression, DiceExpressionError> {
        let mut compact_text: String = String::new();
        for character in text.chars() {
            if !character.is_whitespace() {
                compact_text.push(character.to_ascii_lowercase());
            }
        }

        if compact_text.is_empty() {
            return Err(DiceExpressionError::Empty);
        }

        let die_marker_index: usize = match compact_text.find(DiceExpression::DIE_MARKER) {
            Some(die_marker_index) => die_marker_index,
            None => return DiceExpression::parse_flat_value(text, &compact_text),
        };

        let dice_count_text: &str = &compact_text[..die_marker_index];
        let after_die_marker_text: &str = &compact_text[die_marker_index + 1..];

        let dice_count: u32 = if dice_count_text.is_empty() {
            DiceExpression::IMPLICIT_DICE_COUNT
        } else {
            match dice_count_text.parse::<u32>() {
                Ok(dice_count) if dice_count > 0 => dice_count,
                _ => {
                    return Err(DiceExpressionError::InvalidDiceCount {
                        expression: text.to_string(),
                    });
                }
            }
        };

        let (die_sides_text, flat_modifier_text): (&str, &str) =
            match after_die_marker_text.find(['+', '-']) {
                Some(modifier_sign_index) => after_die_marker_text.split_at(modifier_sign_index),
                None => (after_die_marker_text, ""),
            };

        let die_sides: u32 = match die_sides_text.parse::<u32>() {
            Ok(die_sides) if die_sides > 0 => die_sides,
            _ => {
                return Err(DiceExpressionError::InvalidDieSides {
                    expression: text.to_string(),
                });
            }
        };

        let flat_modifier: i64 = if flat_modifier_text.is_empty() {
            0
        } else {
            match flat_modifier_text.parse::<i64>() {
                Ok(flat_modifier) => flat_modifier,
                Err(_) => {
                    return Err(DiceExpressionError::InvalidModifier {
                        expression: text.to_string(),
                    });
                }
            }
        };

        Ok(DiceExpression {
            dice_count,
            die_sides,
            flat_modifier,
        })
    }

    pub fn dice_count(&self) -> u32 {
        self.dice_count
    }

    pub fn die_sides(&self) -> u32 {
        self.die_sides
    }

    pub fn flat_modifier(&self) -> i64 {
        self.flat_modifier
    }

    pub fn average(&self) -> i64 {
        let doubled_dice_average: i64 =
            i64::from(self.dice_count) * (i64::from(self.die_sides) + 1);
        doubled_dice_average.div_euclid(2) + self.flat_modifier
    }

    pub fn with_doubled_dice(&self) -> DiceExpression {
        DiceExpression {
            dice_count: self
                .dice_count
                .saturating_mul(DiceExpression::CRITICAL_HIT_DICE_MULTIPLIER),
            die_sides: self.die_sides,
            flat_modifier: self.flat_modifier,
        }
    }

    pub fn strengthened(&self, additional_dice: u32, additional_amount: i64) -> DiceExpression {
        DiceExpression {
            dice_count: self.dice_count.saturating_add(additional_dice),
            die_sides: self.die_sides,
            flat_modifier: self.flat_modifier + additional_amount,
        }
    }

    fn parse_flat_value(
        text: &str,
        compact_text: &str,
    ) -> Result<DiceExpression, DiceExpressionError> {
        match compact_text.parse::<i64>() {
            Ok(flat_value) => Ok(DiceExpression {
                dice_count: 0,
                die_sides: 0,
                flat_modifier: flat_value,
            }),
            Err(_) => Err(DiceExpressionError::Unrecognized {
                expression: text.to_string(),
            }),
        }
    }
}

impl TryFrom<String> for DiceExpression {
    type Error = DiceExpressionError;

    fn try_from(text: String) -> Result<DiceExpression, DiceExpressionError> {
        DiceExpression::parse(&text)
    }
}

impl From<DiceExpression> for String {
    fn from(dice: DiceExpression) -> String {
        dice.to_string()
    }
}

impl fmt::Display for DiceExpression {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.dice_count == 0 {
            return write!(formatter, "{}", self.flat_modifier);
        }

        write!(formatter, "{}d{}", self.dice_count, self.die_sides)?;
        if self.flat_modifier != 0 {
            write!(formatter, "{:+}", self.flat_modifier)?;
        }

        Ok(())
    }
}
