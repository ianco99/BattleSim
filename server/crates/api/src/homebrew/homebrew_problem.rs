use content::ContentProblem;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum HomebrewProblem {
    #[error(transparent)]
    Content(#[from] ContentProblem),
    #[error("A name holds at most {maximum_length} characters")]
    NameTooLong { maximum_length: usize },
    #[error(
        "The monster is too long: it takes {size_in_bytes} bytes, and {maximum_size_in_bytes} fit"
    )]
    TooLong {
        size_in_bytes: usize,
        maximum_size_in_bytes: usize,
    },
    #[error("\"{field_name}\" lists {count} entries, and {maximum_count} fit")]
    TooManyEntries {
        field_name: String,
        count: usize,
        maximum_count: usize,
    },
    #[error("\"{field_name}\" is {value}, and the highest value allowed is {maximum}")]
    NumberTooHigh {
        field_name: String,
        value: i64,
        maximum: i64,
    },
    #[error("{dice} rolls too many dice, or dice with too many sides")]
    TooManyDice { dice: String },
    #[error("The monster could not be read: {reason}")]
    Unreadable { reason: String },
}
