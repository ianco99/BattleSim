use std::fmt;

use serde::{Deserialize, Serialize};

use crate::actions::ActionOption;
use crate::combatants::{CreatureSize, SideID};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum CombatantAdjustment {
    HitPoints {
        current: u32,
    },
    MaximumHitPoints {
        maximum: u32,
    },
    TemporaryHitPoints {
        amount: u32,
    },
    SpellSlots {
        slot_level: u32,
        count: u32,
    },
    Resource {
        resource: String,
        count: u32,
    },
    ActionOption {
        action_option: ActionOption,
        is_ready: bool,
    },
    Reaction {
        is_available: bool,
    },
    Action {
        is_available: bool,
    },
    BonusAction {
        is_available: bool,
    },
    Movement {
        remaining_in_feet: u32,
    },
    Name {
        name: String,
    },
    Side {
        side_id: SideID,
    },
    ArmorClass {
        armor_class: u32,
    },
    Speed {
        in_feet: u32,
    },
    Size {
        size: CreatureSize,
    },
}

impl CombatantAdjustment {
    pub fn is_about_hit_points(&self) -> bool {
        matches!(
            self,
            CombatantAdjustment::HitPoints { .. }
                | CombatantAdjustment::MaximumHitPoints { .. }
                | CombatantAdjustment::TemporaryHitPoints { .. }
        )
    }

    pub fn is_about_the_turn(&self) -> bool {
        matches!(
            self,
            CombatantAdjustment::Action { .. }
                | CombatantAdjustment::BonusAction { .. }
                | CombatantAdjustment::Movement { .. }
        )
    }
}

impl fmt::Display for CombatantAdjustment {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CombatantAdjustment::HitPoints { current } => write!(formatter, "now has {current} HP"),
            CombatantAdjustment::MaximumHitPoints { maximum } => {
                write!(formatter, "now has at most {maximum} HP")
            }
            CombatantAdjustment::TemporaryHitPoints { amount } => {
                write!(formatter, "now has {amount} temporary HP")
            }
            CombatantAdjustment::SpellSlots { slot_level, count } => write!(
                formatter,
                "now has {count} spell slots of level {slot_level}"
            ),
            CombatantAdjustment::Resource { resource, count } => {
                write!(formatter, "now has {count} of {resource}")
            }
            CombatantAdjustment::ActionOption {
                action_option,
                is_ready: true,
            } => write!(formatter, "can use {action_option} again"),
            CombatantAdjustment::ActionOption {
                action_option,
                is_ready: false,
            } => write!(formatter, "cannot use {action_option} for now"),
            CombatantAdjustment::Reaction { is_available } => {
                CombatantAdjustment::describe_availability(formatter, "reaction", *is_available)
            }
            CombatantAdjustment::Action { is_available } => {
                CombatantAdjustment::describe_availability(formatter, "action", *is_available)
            }
            CombatantAdjustment::BonusAction { is_available } => {
                CombatantAdjustment::describe_availability(formatter, "bonus action", *is_available)
            }
            CombatantAdjustment::Movement { remaining_in_feet } => {
                write!(formatter, "now has {remaining_in_feet} ft of movement left")
            }
            CombatantAdjustment::Name { name } => write!(formatter, "is now called {name}"),
            CombatantAdjustment::Side { side_id } => write!(formatter, "is now on side {side_id}"),
            CombatantAdjustment::ArmorClass { armor_class } => {
                write!(formatter, "now has AC {armor_class}")
            }
            CombatantAdjustment::Speed { in_feet } => {
                write!(formatter, "now has a speed of {in_feet} ft")
            }
            CombatantAdjustment::Size { size } => write!(formatter, "is now {size}"),
        }
    }
}

impl CombatantAdjustment {
    fn describe_availability(
        formatter: &mut fmt::Formatter<'_>,
        name: &str,
        is_available: bool,
    ) -> fmt::Result {
        if is_available {
            write!(formatter, "has a {name} to use again")
        } else {
            write!(formatter, "has no {name} left")
        }
    }
}
