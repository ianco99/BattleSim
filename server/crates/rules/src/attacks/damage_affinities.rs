use serde::Deserialize;

use crate::attacks::{DamageAdjustment, DamageType};

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DamageAffinities {
    pub vulnerabilities: Vec<DamageType>,
    pub resistances: Vec<DamageType>,
    pub immunities: Vec<DamageType>,
}

impl DamageAffinities {
    pub fn adjustment_for(
        &self,
        damage_type: DamageType,
        has_resistance_to_everything: bool,
    ) -> DamageAdjustment {
        if self.immunities.contains(&damage_type) {
            return DamageAdjustment::Ignored;
        }

        let is_resistant: bool =
            has_resistance_to_everything || self.resistances.contains(&damage_type);
        let is_vulnerable: bool = self.vulnerabilities.contains(&damage_type);
        match (is_resistant, is_vulnerable) {
            (true, true) => DamageAdjustment::HalvedThenDoubled,
            (true, false) => DamageAdjustment::Halved,
            (false, true) => DamageAdjustment::Doubled,
            (false, false) => DamageAdjustment::Unchanged,
        }
    }
}
