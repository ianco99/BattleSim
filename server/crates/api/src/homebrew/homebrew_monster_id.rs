use std::fmt;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, sqlx::Type, TS,
)]
#[serde(transparent)]
#[sqlx(transparent)]
#[ts(export)]
pub struct HomebrewMonsterID(i64);

impl fmt::Display for HomebrewMonsterID {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0)
    }
}
