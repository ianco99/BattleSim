use std::fmt;

use serde::{Deserialize, Serialize};

use crate::attacks::DamageType;
use crate::combatants::Ability;
use crate::conditions::ConditionKind;
use crate::dice::DiceExpression;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum CreatureTrait {
    Aggressive,
    AuraOfProtection {
        bonus: u32,
        radius_in_feet: u32,
    },
    BloodFrenzy,
    BrutalCritical {
        additional_dice: u32,
    },
    Elusive,
    Evasion,
    ExtraDamageOncePerTurn {
        name: String,
        dice: DiceExpression,
        #[serde(default)]
        damage_type: Option<DamageType>,
        #[serde(default)]
        is_target_wounded: bool,
    },
    Flyby,
    ImprovedCritical {
        lowest_roll: u32,
    },
    InitiativeAdvantage,
    Lucky,
    MagicResistance,
    PackTactics,
    Regeneration {
        amount: u32,
        #[serde(default)]
        stopped_by: Vec<DamageType>,
        #[serde(default)]
        is_only_below_half: bool,
    },
    RelentlessEndurance,
    SavingThrowAdvantage {
        ability: Ability,
        #[serde(default)]
        is_only_against_magic: bool,
    },
    SavingThrowAdvantageAgainst {
        condition: ConditionKind,
    },
    SneakAttack {
        dice: DiceExpression,
    },
    UndeadFortitude,
}

impl fmt::Display for CreatureTrait {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name: &str = match self {
            CreatureTrait::Aggressive => "Aggressive",
            CreatureTrait::AuraOfProtection { .. } => "Aura of Protection",
            CreatureTrait::BloodFrenzy => "Blood Frenzy",
            CreatureTrait::BrutalCritical { .. } => "Brutal Critical",
            CreatureTrait::Elusive => "Elusive",
            CreatureTrait::Evasion => "Evasion",
            CreatureTrait::ExtraDamageOncePerTurn { name, .. } => name,
            CreatureTrait::Flyby => "Flyby",
            CreatureTrait::ImprovedCritical { .. } => "Improved Critical",
            CreatureTrait::InitiativeAdvantage => "Initiative Advantage",
            CreatureTrait::Lucky => "Lucky",
            CreatureTrait::MagicResistance => "Magic Resistance",
            CreatureTrait::PackTactics => "Pack Tactics",
            CreatureTrait::Regeneration { .. } => "Regeneration",
            CreatureTrait::RelentlessEndurance => "Relentless Endurance",
            CreatureTrait::SavingThrowAdvantage { .. } => "Saving Throw Advantage",
            CreatureTrait::SavingThrowAdvantageAgainst { .. } => "Resilience",
            CreatureTrait::SneakAttack { .. } => "Sneak Attack",
            CreatureTrait::UndeadFortitude => "Undead Fortitude",
        };
        write!(formatter, "{name}")
    }
}
