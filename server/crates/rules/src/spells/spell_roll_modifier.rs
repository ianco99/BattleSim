use crate::dice::DiceRoll;
use crate::spells::SpellSource;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpellRollModifier {
    pub source: SpellSource,
    pub dice_roll: DiceRoll,
    pub amount: i64,
}

impl SpellRollModifier {
    pub fn bonus(source: SpellSource, dice_roll: DiceRoll) -> SpellRollModifier {
        SpellRollModifier {
            source,
            amount: dice_roll.total(),
            dice_roll,
        }
    }

    pub fn penalty(source: SpellSource, dice_roll: DiceRoll) -> SpellRollModifier {
        SpellRollModifier {
            source,
            amount: -dice_roll.total(),
            dice_roll,
        }
    }

    pub fn total_of(spell_modifiers: &[SpellRollModifier]) -> i64 {
        let mut total: i64 = 0;
        for spell_modifier in spell_modifiers {
            total += spell_modifier.amount;
        }
        total
    }
}
