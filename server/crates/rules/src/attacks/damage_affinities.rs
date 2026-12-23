use serde::{Deserialize, Serialize};

use crate::attacks::{DamageAdjustment, DamageType};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(default, deny_unknown_fields)]
pub struct DamageAffinities {
    pub vulnerabilities: Vec<DamageType>,
    pub resistances: Vec<DamageType>,
    pub immunities: Vec<DamageType>,
    pub resistances_to_nonmagical_attacks: Vec<DamageType>,
    pub immunities_to_nonmagical_attacks: Vec<DamageType>,
}

impl DamageAffinities {
    pub fn adjustment_for(
        &self,
        damage_type: DamageType,
        is_from_nonmagical_attack: bool,
        has_other_resistance: bool,
    ) -> DamageAdjustment {
        let is_immune: bool = self.immunities.contains(&damage_type)
            || (is_from_nonmagical_attack
                && self.immunities_to_nonmagical_attacks.contains(&damage_type));
        if is_immune {
            return DamageAdjustment::Ignored;
        }

        let is_resistant: bool = has_other_resistance
            || self.resistances.contains(&damage_type)
            || (is_from_nonmagical_attack
                && self
                    .resistances_to_nonmagical_attacks
                    .contains(&damage_type));
        let is_vulnerable: bool = self.vulnerabilities.contains(&damage_type);
        match (is_resistant, is_vulnerable) {
            (true, true) => DamageAdjustment::HalvedThenDoubled,
            (true, false) => DamageAdjustment::Halved,
            (false, true) => DamageAdjustment::Doubled,
            (false, false) => DamageAdjustment::Unchanged,
        }
    }
}
