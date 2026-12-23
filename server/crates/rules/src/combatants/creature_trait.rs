use std::fmt;

use serde::{Deserialize, Serialize};

use crate::attacks::DamageType;
use crate::combatants::Ability;
use crate::conditions::ConditionKind;
use crate::dice::DiceExpression;
use crate::effects::Effect;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum CreatureTrait {
    Aggressive,
    Aura {
        name: String,
        radius_in_feet: u32,
        #[serde(default)]
        is_on_own_turn: bool,
        #[serde(default)]
        is_sparing_allies: bool,
        effects: Vec<Effect>,
    },
    AuraOfProtection {
        bonus: u32,
        radius_in_feet: u32,
    },
    BloodFrenzy,
    BrutalCritical {
        additional_dice: u32,
    },
    DeathBurst {
        name: String,
        radius_in_feet: u32,
        effects: Vec<Effect>,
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
        #[serde(default)]
        is_ally_next_to_target: bool,
    },
    Flyby,
    ImprovedCritical {
        lowest_roll: u32,
    },
    InitiativeAdvantage,
    LegendaryResistance,
    Lucky,
    MagicResistance,
    MagicWeapons,
    PackTactics,
    Parry {
        armor_class_bonus: u32,
    },
    PunishingTouch {
        name: String,
        effects: Vec<Effect>,
    },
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

impl CreatureTrait {
    pub fn name(&self) -> &str {
        match self {
            CreatureTrait::Aggressive => "Aggressive",
            CreatureTrait::Aura { name, .. } => name,
            CreatureTrait::AuraOfProtection { .. } => "Aura of Protection",
            CreatureTrait::BloodFrenzy => "Blood Frenzy",
            CreatureTrait::BrutalCritical { .. } => "Brutal Critical",
            CreatureTrait::DeathBurst { name, .. } => name,
            CreatureTrait::Elusive => "Elusive",
            CreatureTrait::Evasion => "Evasion",
            CreatureTrait::ExtraDamageOncePerTurn { name, .. } => name,
            CreatureTrait::Flyby => "Flyby",
            CreatureTrait::ImprovedCritical { .. } => "Improved Critical",
            CreatureTrait::InitiativeAdvantage => "Initiative Advantage",
            CreatureTrait::LegendaryResistance => "Legendary Resistance",
            CreatureTrait::Lucky => "Lucky",
            CreatureTrait::MagicResistance => "Magic Resistance",
            CreatureTrait::MagicWeapons => "Magic Weapons",
            CreatureTrait::PackTactics => "Pack Tactics",
            CreatureTrait::Parry { .. } => "Parry",
            CreatureTrait::PunishingTouch { name, .. } => name,
            CreatureTrait::Regeneration { .. } => "Regeneration",
            CreatureTrait::RelentlessEndurance => "Relentless Endurance",
            CreatureTrait::SavingThrowAdvantage { .. } => "Saving Throw Advantage",
            CreatureTrait::SavingThrowAdvantageAgainst { .. } => "Resilience",
            CreatureTrait::SneakAttack { .. } => "Sneak Attack",
            CreatureTrait::UndeadFortitude => "Undead Fortitude",
        }
    }

    pub fn effects(&self) -> &[Effect] {
        match self {
            CreatureTrait::Aura { effects, .. }
            | CreatureTrait::DeathBurst { effects, .. }
            | CreatureTrait::PunishingTouch { effects, .. } => effects,
            _ => &[],
        }
    }
}

impl fmt::Display for CreatureTrait {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.name())
    }
}
