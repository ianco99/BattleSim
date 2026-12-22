use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DamageAdjustment {
    Unchanged,
    Halved,
    Doubled,
    HalvedThenDoubled,
    Ignored,
}

impl DamageAdjustment {
    const FACTOR: u32 = 2;

    pub fn adjusted_amount(&self, amount: u32) -> u32 {
        match self {
            DamageAdjustment::Unchanged => amount,
            DamageAdjustment::Halved => amount / DamageAdjustment::FACTOR,
            DamageAdjustment::Doubled => amount.saturating_mul(DamageAdjustment::FACTOR),
            DamageAdjustment::HalvedThenDoubled => {
                amount / DamageAdjustment::FACTOR * DamageAdjustment::FACTOR
            }
            DamageAdjustment::Ignored => 0,
        }
    }
}

impl fmt::Display for DamageAdjustment {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let description: &str = match self {
            DamageAdjustment::Unchanged => "unchanged",
            DamageAdjustment::Halved => "halved by resistance",
            DamageAdjustment::Doubled => "doubled by vulnerability",
            DamageAdjustment::HalvedThenDoubled => {
                "halved by resistance, then doubled by vulnerability"
            }
            DamageAdjustment::Ignored => "ignored by immunity",
        };
        write!(formatter, "{description}")
    }
}
