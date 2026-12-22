use serde::Deserialize;

use crate::conditions::ConditionKind;
use crate::dice::DiceExpression;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum LastingEffect {
    RollBonus { dice: DiceExpression },
    RollPenalty { dice: DiceExpression },
    ArmorClassBonus { amount: u32 },
    ImposeCondition { condition: ConditionKind },
    AttackersHaveAdvantage,
    ImmunityToSpell { spell_id: String },
}

impl LastingEffect {
    pub fn is_any_harmful(lasting_effects: &[LastingEffect]) -> bool {
        for lasting_effect in lasting_effects {
            if lasting_effect.is_harmful() {
                return true;
            }
        }
        false
    }

    pub fn is_harmful(&self) -> bool {
        match self {
            LastingEffect::RollPenalty { .. } | LastingEffect::AttackersHaveAdvantage => true,
            LastingEffect::ImposeCondition { condition } => *condition != ConditionKind::Invisible,
            LastingEffect::RollBonus { .. }
            | LastingEffect::ArmorClassBonus { .. }
            | LastingEffect::ImmunityToSpell { .. } => false,
        }
    }
}
