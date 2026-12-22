use serde::Deserialize;

use crate::attacks::DamageType;

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DamageAffinities {
    pub vulnerabilities: Vec<DamageType>,
    pub resistances: Vec<DamageType>,
    pub immunities: Vec<DamageType>,
}
