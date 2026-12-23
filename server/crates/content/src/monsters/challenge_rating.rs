use std::fmt;

use serde::{Deserialize, Serialize};

use crate::monsters::ChallengeRatingError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export, type = "string"))]
#[serde(try_from = "String", into = "String")]
pub enum ChallengeRating {
    OneEighth,
    OneQuarter,
    OneHalf,
    Whole { rating: u32 },
}

impl ChallengeRating {
    const ONE_EIGHTH_TEXT: &str = "1/8";
    const ONE_QUARTER_TEXT: &str = "1/4";
    const ONE_HALF_TEXT: &str = "1/2";
    const HIGHEST_RATING: u32 = 30;
    const LOWEST_PROFICIENCY_BONUS: u32 = 2;
    const RATINGS_PER_PROFICIENCY_BONUS_POINT: u32 = 4;

    pub fn rounded_down(&self) -> u32 {
        match *self {
            ChallengeRating::OneEighth | ChallengeRating::OneQuarter | ChallengeRating::OneHalf => {
                0
            }
            ChallengeRating::Whole { rating } => rating,
        }
    }

    pub fn proficiency_bonus(&self) -> u32 {
        match *self {
            ChallengeRating::OneEighth | ChallengeRating::OneQuarter | ChallengeRating::OneHalf => {
                ChallengeRating::LOWEST_PROFICIENCY_BONUS
            }
            ChallengeRating::Whole { rating } => {
                ChallengeRating::LOWEST_PROFICIENCY_BONUS
                    + rating.saturating_sub(1)
                        / ChallengeRating::RATINGS_PER_PROFICIENCY_BONUS_POINT
            }
        }
    }
}

impl TryFrom<String> for ChallengeRating {
    type Error = ChallengeRatingError;

    fn try_from(text: String) -> Result<ChallengeRating, ChallengeRatingError> {
        match text.as_str() {
            ChallengeRating::ONE_EIGHTH_TEXT => return Ok(ChallengeRating::OneEighth),
            ChallengeRating::ONE_QUARTER_TEXT => return Ok(ChallengeRating::OneQuarter),
            ChallengeRating::ONE_HALF_TEXT => return Ok(ChallengeRating::OneHalf),
            _ => {}
        }

        match text.parse::<u32>() {
            Ok(rating) if rating <= ChallengeRating::HIGHEST_RATING => {
                Ok(ChallengeRating::Whole { rating })
            }
            _ => Err(ChallengeRatingError { text }),
        }
    }
}

impl From<ChallengeRating> for String {
    fn from(challenge_rating: ChallengeRating) -> String {
        challenge_rating.to_string()
    }
}

impl fmt::Display for ChallengeRating {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ChallengeRating::OneEighth => write!(formatter, "{}", ChallengeRating::ONE_EIGHTH_TEXT),
            ChallengeRating::OneQuarter => {
                write!(formatter, "{}", ChallengeRating::ONE_QUARTER_TEXT)
            }
            ChallengeRating::OneHalf => write!(formatter, "{}", ChallengeRating::ONE_HALF_TEXT),
            ChallengeRating::Whole { rating } => write!(formatter, "{rating}"),
        }
    }
}
