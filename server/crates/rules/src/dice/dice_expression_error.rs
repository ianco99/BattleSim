use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DiceExpressionError {
    #[error("Dice expression is empty")]
    Empty,
    #[error("Dice expression \"{expression}\" is neither dice nor a number")]
    Unrecognized { expression: String },
    #[error("Dice expression \"{expression}\" has an invalid dice count")]
    InvalidDiceCount { expression: String },
    #[error("Dice expression \"{expression}\" has an invalid die size")]
    InvalidDieSides { expression: String },
    #[error("Dice expression \"{expression}\" has an invalid modifier")]
    InvalidModifier { expression: String },
}
