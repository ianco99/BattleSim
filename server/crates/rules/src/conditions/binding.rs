use std::fmt;

use serde::{Deserialize, Serialize};

use crate::attacks::DamageAffinities;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(deny_unknown_fields)]
pub struct Binding {
    pub name: String,
    pub armor_class: u32,
    pub hit_points: u32,
    #[serde(default)]
    pub damage_affinities: DamageAffinities,
}

impl fmt::Display for Binding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{} (AC {}, {} HP)",
            self.name, self.armor_class, self.hit_points
        )
    }
}
