use serde::{Deserialize, Serialize};

use crate::dice::DiceRoll;
use crate::effects::EffectSource;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RollModifier {
    pub source: EffectSource,
    pub dice_roll: DiceRoll,
    pub amount: i64,
}

impl RollModifier {
    pub fn bonus(source: EffectSource, dice_roll: DiceRoll) -> RollModifier {
        RollModifier {
            source,
            amount: dice_roll.total(),
            dice_roll,
        }
    }

    pub fn penalty(source: EffectSource, dice_roll: DiceRoll) -> RollModifier {
        RollModifier {
            source,
            amount: -dice_roll.total(),
            dice_roll,
        }
    }

    pub fn total_of(roll_modifiers: &[RollModifier]) -> i64 {
        let mut total: i64 = 0;
        for roll_modifier in roll_modifiers {
            total += roll_modifier.amount;
        }
        total
    }
}
