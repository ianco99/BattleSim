use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum AttackRange {
    Melee {
        reach_in_feet: u32,
    },
    Ranged {
        normal_range_in_feet: u32,
        long_range_in_feet: u32,
    },
}

impl AttackRange {
    pub fn is_ranged(&self) -> bool {
        match self {
            AttackRange::Melee { .. } => false,
            AttackRange::Ranged { .. } => true,
        }
    }

    pub fn normal_distance_in_feet(&self) -> u32 {
        match *self {
            AttackRange::Melee { reach_in_feet } => reach_in_feet,
            AttackRange::Ranged {
                normal_range_in_feet,
                ..
            } => normal_range_in_feet,
        }
    }

    pub fn longest_distance_in_feet(&self) -> u32 {
        match *self {
            AttackRange::Melee { reach_in_feet } => reach_in_feet,
            AttackRange::Ranged {
                long_range_in_feet, ..
            } => long_range_in_feet,
        }
    }

    pub fn can_reach(&self, distance_in_feet: u32) -> bool {
        match *self {
            AttackRange::Melee { reach_in_feet } => distance_in_feet <= reach_in_feet,
            AttackRange::Ranged {
                long_range_in_feet, ..
            } => distance_in_feet <= long_range_in_feet,
        }
    }

    pub fn is_leaving_melee_reach(
        &self,
        distance_before_in_feet: u32,
        distance_after_in_feet: u32,
    ) -> bool {
        !self.is_ranged()
            && self.can_reach(distance_before_in_feet)
            && !self.can_reach(distance_after_in_feet)
    }

    pub fn is_beyond_normal_range(&self, distance_in_feet: u32) -> bool {
        match *self {
            AttackRange::Melee { .. } => false,
            AttackRange::Ranged {
                normal_range_in_feet,
                ..
            } => distance_in_feet > normal_range_in_feet,
        }
    }
}

impl fmt::Display for AttackRange {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AttackRange::Melee { reach_in_feet } => write!(formatter, "reach {reach_in_feet} ft"),
            AttackRange::Ranged {
                normal_range_in_feet,
                long_range_in_feet,
            } => write!(
                formatter,
                "range {normal_range_in_feet}/{long_range_in_feet} ft"
            ),
        }
    }
}
