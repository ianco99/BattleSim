use serde::{Deserialize, Serialize};

use crate::actions::{ActionAim, ActionCost, ReadiedAction};
use crate::areas::AreaID;
use crate::battlefields::Position;
use crate::combat::Maneuver;
use crate::combatants::CombatantID;
use crate::conditions::Condition;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum Intent {
    Move {
        combatant_id: CombatantID,
        waypoints: Vec<Position>,
    },
    MoveAggressively {
        combatant_id: CombatantID,
        target_id: CombatantID,
        waypoints: Vec<Position>,
    },
    Dash {
        combatant_id: CombatantID,
        action_cost: ActionCost,
    },
    Disengage {
        combatant_id: CombatantID,
        action_cost: ActionCost,
    },
    Dodge {
        combatant_id: CombatantID,
        action_cost: ActionCost,
    },
    Help {
        combatant_id: CombatantID,
        target_id: CombatantID,
        action_cost: ActionCost,
    },
    Hide {
        combatant_id: CombatantID,
        action_cost: ActionCost,
    },
    Stabilize {
        combatant_id: CombatantID,
        target_id: CombatantID,
    },
    Ready {
        combatant_id: CombatantID,
        readied_action: ReadiedAction,
    },
    DropProne {
        combatant_id: CombatantID,
    },
    StandUp {
        combatant_id: CombatantID,
    },
    Attack {
        attacker_id: CombatantID,
        target_id: CombatantID,
        attack_index: usize,
    },
    PerformManeuver {
        combatant_id: CombatantID,
        target_id: CombatantID,
        maneuver: Maneuver,
    },
    ReleaseGrapple {
        combatant_id: CombatantID,
        target_id: CombatantID,
    },
    UseSpecialAction {
        combatant_id: CombatantID,
        special_action_index: usize,
        aim: ActionAim,
    },
    CastSpell {
        caster_id: CombatantID,
        spell_index: usize,
        casting_level: u32,
        aim: ActionAim,
    },
    CastReactionSpell {
        caster_id: CombatantID,
        spell_index: usize,
        casting_level: u32,
    },
    RepeatSpell {
        caster_id: CombatantID,
        spell_index: usize,
        aim: ActionAim,
    },
    Parry {
        combatant_id: CombatantID,
    },
    MoveArea {
        combatant_id: CombatantID,
        area_id: AreaID,
        aim: ActionAim,
    },
    EndConcentration {
        combatant_id: CombatantID,
    },
    BreakFree {
        combatant_id: CombatantID,
        condition: Condition,
    },
    AttackBinding {
        attacker_id: CombatantID,
        bound_combatant_id: CombatantID,
        condition: Condition,
        attack_index: usize,
    },
    TakeOpportunityAttack {
        combatant_id: CombatantID,
        attack_index: usize,
    },
    TakeReadiedAttack {
        combatant_id: CombatantID,
        target_id: CombatantID,
    },
    TakeReadiedMove {
        combatant_id: CombatantID,
        waypoints: Vec<Position>,
    },
    DeclineReaction {
        combatant_id: CombatantID,
    },
    EndTurn {
        combatant_id: CombatantID,
    },
}

impl Intent {
    pub fn is_possible_at_any_time(&self) -> bool {
        !matches!(
            self,
            Intent::EndTurn { .. }
                | Intent::DeclineReaction { .. }
                | Intent::Parry { .. }
                | Intent::CastReactionSpell { .. }
                | Intent::TakeOpportunityAttack { .. }
                | Intent::TakeReadiedAttack { .. }
                | Intent::TakeReadiedMove { .. }
        )
    }

    pub fn actor_id(&self) -> CombatantID {
        match self {
            Intent::Move { combatant_id, .. }
            | Intent::MoveAggressively { combatant_id, .. }
            | Intent::Dash { combatant_id, .. }
            | Intent::Disengage { combatant_id, .. }
            | Intent::Dodge { combatant_id, .. }
            | Intent::Help { combatant_id, .. }
            | Intent::Hide { combatant_id, .. }
            | Intent::Stabilize { combatant_id, .. }
            | Intent::Ready { combatant_id, .. }
            | Intent::DropProne { combatant_id, .. }
            | Intent::StandUp { combatant_id, .. }
            | Intent::Parry { combatant_id }
            | Intent::PerformManeuver { combatant_id, .. }
            | Intent::ReleaseGrapple { combatant_id, .. }
            | Intent::UseSpecialAction { combatant_id, .. }
            | Intent::MoveArea { combatant_id, .. }
            | Intent::EndConcentration { combatant_id, .. }
            | Intent::BreakFree { combatant_id, .. }
            | Intent::TakeOpportunityAttack { combatant_id, .. }
            | Intent::TakeReadiedAttack { combatant_id, .. }
            | Intent::TakeReadiedMove { combatant_id, .. }
            | Intent::DeclineReaction { combatant_id, .. }
            | Intent::EndTurn { combatant_id, .. } => *combatant_id,
            Intent::Attack { attacker_id, .. } | Intent::AttackBinding { attacker_id, .. } => {
                *attacker_id
            }
            Intent::CastSpell { caster_id, .. }
            | Intent::CastReactionSpell { caster_id, .. }
            | Intent::RepeatSpell { caster_id, .. } => *caster_id,
        }
    }
}
