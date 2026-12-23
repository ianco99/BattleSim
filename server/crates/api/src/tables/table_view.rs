use rules::combat::BattlePhase;
use rules::combatants::{CombatantID, SideID};
use rules::rulesets::Edition;
use serde::Serialize;
use ts_rs::TS;

use crate::accounts::UserID;
use crate::rooms::RoomRole;
use crate::tables::{
    AreaView, AwayCombatantView, BattlefieldSettings, ClaimRequest, CombatantView, DecisionView,
    MapPlacement, SceneView,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum PhaseView {
    Setup,
    InProgress,
    Ended { winning_side_id: Option<SideID> },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct MemberView {
    pub user_id: UserID,
    pub username: String,
    pub role: RoomRole,
    pub is_connected: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TurnSlotView {
    pub combatant_ids: Vec<CombatantID>,
    pub is_current: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TurnView {
    pub combatant_id: CombatantID,
    pub has_used_action: bool,
    pub has_used_bonus_action: bool,
    pub has_attacked: bool,
    pub has_disengaged: bool,
    pub remaining_movement_in_feet: u32,
    pub remaining_attacks: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct TableView {
    pub edition: Edition,
    pub phase: PhaseView,
    pub round: u32,
    pub step_number: u32,
    pub turn_order: Vec<TurnSlotView>,
    pub active_turns: Vec<TurnView>,
    pub decision: Option<DecisionView>,
    pub combatants: Vec<CombatantView>,
    pub areas: Vec<AreaView>,
    pub battlefield: BattlefieldSettings,
    pub map_placement: Option<MapPlacement>,
    pub members: Vec<MemberView>,
    pub claim_requests: Vec<ClaimRequest>,
    pub is_claiming_enabled: bool,
    pub are_hit_points_visible: bool,
    pub is_automatic_play_paused: bool,
    pub is_field_of_view_hiding_enabled: bool,
    pub is_ending_automatic: bool,
    pub is_curtain_drawn: bool,
    pub can_players_move_freely: bool,
    pub is_saved_battle_unreadable: bool,
    pub away_combatants: Vec<AwayCombatantView>,
    pub scenes: Vec<SceneView>,
    pub undo_label: Option<String>,
    pub redo_label: Option<String>,
}

impl PhaseView {
    pub fn create(battle_phase: BattlePhase) -> PhaseView {
        match battle_phase {
            BattlePhase::Setup => PhaseView::Setup,
            BattlePhase::InProgress => PhaseView::InProgress,
            BattlePhase::Ended { winning_side_id } => PhaseView::Ended { winning_side_id },
        }
    }
}
