use serde::{Deserialize, Serialize};

use crate::combatants::Ability;
use crate::dice::DiceExpression;
use crate::spells::SpellAttackKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum SpellResolution {
    Automatic,
    AttackRoll {
        kind: SpellAttackKind,
    },
    HitPointPool {
        dice: DiceExpression,
    },
    SavingThrow {
        ability: Ability,
        is_damage_halved_on_success: bool,
        #[serde(default)]
        is_repeated_each_turn: bool,
    },
}
