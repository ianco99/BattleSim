use serde::{Deserialize, Serialize};

use crate::actions::{ActionAim, ActionCost, ReadiedAction};
use crate::battlefields::Position;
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
