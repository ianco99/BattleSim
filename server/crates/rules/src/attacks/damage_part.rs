use std::fmt;

use crate::attacks::{DamageAdjustment, DamageType};
use crate::dice::DiceRoll;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DamagePart {
    pub damage_type: DamageType,
    pub damage_roll: Option<DiceRoll>,
    pub is_halved_by_saving_throw: bool,
    pub adjustment: DamageAdjustment,
    pub amount: u32,
}

impl fmt::Display for DamagePart {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} {} damage", self.amount, self.damage_type)?;
        if let Some(damage_roll) = &self.damage_roll {
            write!(formatter, " ({damage_roll})")?;
        }
        if self.is_halved_by_saving_throw {
            write!(formatter, ", halved by the saving throw")?;
        }
        if self.adjustment != DamageAdjustment::Unchanged {
            write!(formatter, ", {}", self.adjustment)?;
        }
        Ok(())
    }
}
