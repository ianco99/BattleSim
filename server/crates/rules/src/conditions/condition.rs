use std::fmt;

use crate::combatants::CombatantID;
use crate::rulesets::Ruleset;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition {
    Blinded,
    Charmed { charmer_id: CombatantID },
    Deafened,
    Frightened { source_id: CombatantID },
    Grappled { grappler_id: CombatantID },
    Incapacitated,
    Invisible,
    Paralyzed,
    Petrified,
    Poisoned,
    Prone,
    Restrained,
    Stunned,
    Unconscious,
}

impl Condition {
    const NEARBY_DISTANCE_IN_FEET: u32 = 5;

    pub fn caused_by(&self) -> Option<CombatantID> {
        match *self {
            Condition::Charmed { charmer_id } => Some(charmer_id),
            Condition::Frightened { source_id } => Some(source_id),
            Condition::Grappled { grappler_id } => Some(grappler_id),
            _ => None,
        }
    }

    pub fn is_incapacitating(&self) -> bool {
        matches!(
            self,
            Condition::Incapacitated
                | Condition::Paralyzed
                | Condition::Petrified
                | Condition::Stunned
                | Condition::Unconscious
        )
    }

    pub fn stops_movement(&self, ruleset: &dyn Ruleset) -> bool {
        match self {
            Condition::Grappled { .. }
            | Condition::Paralyzed
            | Condition::Petrified
            | Condition::Restrained
            | Condition::Unconscious => true,
            Condition::Stunned => !ruleset.can_move_while_stunned(),
            _ => false,
        }
    }

    pub fn gives_attackers_advantage(&self, distance_in_feet: u32) -> bool {
        match self {
            Condition::Paralyzed
            | Condition::Petrified
            | Condition::Restrained
            | Condition::Stunned
            | Condition::Unconscious => true,
            Condition::Prone => distance_in_feet <= Condition::NEARBY_DISTANCE_IN_FEET,
            _ => false,
        }
    }

    pub fn gives_attackers_disadvantage(&self, distance_in_feet: u32) -> bool {
        *self == Condition::Prone && distance_in_feet > Condition::NEARBY_DISTANCE_IN_FEET
    }

    pub fn hinders_attack_on(&self, target_id: CombatantID, ruleset: &dyn Ruleset) -> bool {
        match *self {
            Condition::Frightened { .. }
            | Condition::Poisoned
            | Condition::Prone
            | Condition::Restrained => true,
            Condition::Grappled { grappler_id } => {
                ruleset.is_grappled_attacker_hindered_against_others() && grappler_id != target_id
            }
            _ => false,
        }
    }

    pub fn hinders_ability_checks(&self) -> bool {
        matches!(self, Condition::Frightened { .. } | Condition::Poisoned)
    }

    pub fn turns_hits_into_critical_hits(&self, distance_in_feet: u32) -> bool {
        matches!(self, Condition::Paralyzed | Condition::Unconscious)
            && distance_in_feet <= Condition::NEARBY_DISTANCE_IN_FEET
    }
}

impl fmt::Display for Condition {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Condition::Blinded => write!(formatter, "blinded"),
            Condition::Charmed { charmer_id } => {
                write!(formatter, "charmed by combatant {charmer_id}")
            }
            Condition::Deafened => write!(formatter, "deafened"),
            Condition::Frightened { source_id } => {
                write!(formatter, "frightened of combatant {source_id}")
            }
            Condition::Grappled { grappler_id } => {
                write!(formatter, "grappled by combatant {grappler_id}")
            }
            Condition::Incapacitated => write!(formatter, "incapacitated"),
            Condition::Invisible => write!(formatter, "invisible"),
            Condition::Paralyzed => write!(formatter, "paralyzed"),
            Condition::Petrified => write!(formatter, "petrified"),
            Condition::Poisoned => write!(formatter, "poisoned"),
            Condition::Prone => write!(formatter, "prone"),
            Condition::Restrained => write!(formatter, "restrained"),
            Condition::Stunned => write!(formatter, "stunned"),
            Condition::Unconscious => write!(formatter, "unconscious"),
        }
    }
}
