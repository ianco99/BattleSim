use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
#[error("\"{text}\" is not a challenge rating (1/8, 1/4, 1/2 or 0 to 30)")]
pub struct ChallengeRatingError {
    pub text: String,
}
