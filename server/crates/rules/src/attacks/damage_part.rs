use std::fmt;

use serde::{Deserialize, Serialize};

use crate::attacks::{DamageAdjustment, DamageType};
use crate::dice::DiceRoll;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DamagePart {
    pub damage_type: DamageType,
    pub damage_roll: Option<DiceRoll>,
    pub is_halved_by_saving_throw: bool,
    pub adjustment: DamageAdjustment,
    pub amount: u32,
}

impl DamagePart {
    const DAMAGE_DIVISOR_AFTER_SAVING_THROW: u32 = 2;

    pub fn from_roll(
        damage_roll: DiceRoll,
        damage_type: DamageType,
        adjustment: DamageAdjustment,
        is_halved_by_saving_throw: bool,
    ) -> DamagePart {
        let mut amount: u32 = damage_roll.total_at_least_zero();
        if is_halved_by_saving_throw {
            amount /= DamagePart::DAMAGE_DIVISOR_AFTER_SAVING_THROW;
        }

        DamagePart {
            damage_type,
            damage_roll: Some(damage_roll),
            is_halved_by_saving_throw,
            adjustment,
            amount: adjustment.adjusted_amount(amount),
        }
    }

    pub fn total_amount(damage_parts: &[DamagePart]) -> u32 {
        let mut total_amount: u32 = 0;
        for damage_part in damage_parts {
            total_amount = total_amount.saturating_add(damage_part.amount);
        }
        total_amount
    }

    pub fn amount_of(damage_parts: &[DamagePart], damage_type: Option<DamageType>) -> u32 {
        let damage_type: DamageType = match damage_type {
            Some(damage_type) => damage_type,
            None => return DamagePart::total_amount(damage_parts),
        };
        let mut amount: u32 = 0;
        for damage_part in damage_parts {
            if damage_part.damage_type == damage_type {
                amount = amount.saturating_add(damage_part.amount);
            }
        }
        amount
    }

    pub fn includes_any(damage_parts: &[DamagePart], damage_type: DamageType) -> bool {
        for damage_part in damage_parts {
            if damage_part.damage_type == damage_type && damage_part.amount > 0 {
                return true;
            }
        }
        false
    }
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
