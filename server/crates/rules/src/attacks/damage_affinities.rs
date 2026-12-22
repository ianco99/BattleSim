use serde::{Deserialize, Serialize};

use crate::attacks::{DamageAdjustment, DamageType};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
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
        has_other_resistance: bool,
    ) -> DamageAdjustment {
        if self.immunities.contains(&damage_type) {
            return DamageAdjustment::Ignored;
        }

        let is_resistant: bool = has_other_resistance || self.resistances.contains(&damage_type);
        let is_vulnerable: bool = self.vulnerabilities.contains(&damage_type);
        match (is_resistant, is_vulnerable) {
            (true, true) => DamageAdjustment::HalvedThenDoubled,
            (true, false) => DamageAdjustment::Halved,
            (false, true) => DamageAdjustment::Doubled,
            (false, false) => DamageAdjustment::Unchanged,
        }
    }
}
