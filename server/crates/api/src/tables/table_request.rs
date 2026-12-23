use rules::battlefields::Position;
use rules::combat::{DungeonMasterCommand, Intent};
use rules::combatants::{CombatantID, SideID};
use rules::dice::DiceExpression;
use serde::Deserialize;
use ts_rs::TS;

use crate::characters::CharacterID;
use crate::homebrew::HomebrewMonsterID;
use crate::tables::{
    BattlefieldSettings, ClaimSubject, CombatantController, MapPlacement, StrokeDraft,
};

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum TableRequest {
    SubmitIntent {
        intent: Intent,
    },
    CommandBattle {
        command: DungeonMasterCommand,
    },
    StartBattle,
    RestartBattle {
        are_combatants_kept: bool,
    },
    Undo,
    Redo,
    GoBackToStep {
        step_number: u32,
    },
    CommandBattleTogether {
        commands: Vec<DungeonMasterCommand>,
        is_secret: bool,
    },
    RollDice {
        label: String,
        dice: DiceExpression,
        is_secret: bool,
    },
    MoveToken {
        combatant_id: CombatantID,
        position: Position,
    },
    DuplicateCombatant {
        combatant_id: CombatantID,
        count: u32,
    },
    BringBackCombatants {
        combatant_ids: Vec<CombatantID>,
        position: Option<Position>,
    },
    AddMonsters {
        monster_id: String,
        count: u32,
        side_id: SideID,
        position: Option<Position>,
        is_automatic: bool,
        is_concealed: bool,
    },
    AddHomebrewMonsters {
        homebrew_monster_id: HomebrewMonsterID,
        count: u32,
        side_id: SideID,
        position: Option<Position>,
        is_automatic: bool,
        is_concealed: bool,
    },
    AddCharacter {
        character_id: CharacterID,
        side_id: SideID,
        position: Option<Position>,
    },
    SetController {
        combatant_id: CombatantID,
        controller: CombatantController,
    },
    SetConcealed {
        combatant_id: CombatantID,
        is_concealed: bool,
    },
    SetClaiming {
        is_enabled: bool,
    },
    RequestClaim {
        subject: ClaimSubject,
    },
    WithdrawClaim {
        claim_id: u32,
    },
    AnswerClaim {
        claim_id: u32,
        is_approved: bool,
    },
    ReleaseCombatant {
        combatant_id: CombatantID,
    },
    SetHitPointsVisible {
        is_visible: bool,
    },
    SetAutomaticPlayPaused {
        is_paused: bool,
    },
    SetBattlefield {
        battlefield: BattlefieldSettings,
    },
    PlaceMap {
        map_placement: MapPlacement,
    },
    RemoveMap,
    AddScene {
        name: String,
        battlefield: BattlefieldSettings,
    },
    RenameScene {
        scene_id: u32,
        name: String,
    },
    RemoveScene {
        scene_id: u32,
    },
    SwitchScene {
        scene_id: u32,
        companion_ids: Vec<CombatantID>,
        is_curtain_drawn: bool,
    },
    SetCurtain {
        is_drawn: bool,
    },
    SetPlayersMoveFreely {
        is_enabled: bool,
    },
    DrawStroke {
        shape: StrokeDraft,
    },
    EraseStrokes {
        stroke_ids: Vec<u32>,
    },
    ClearStrokes,
}

impl TableRequest {
    pub fn is_remembered(&self) -> bool {
        !matches!(
            self,
            TableRequest::RequestClaim { .. }
                | TableRequest::WithdrawClaim { .. }
                | TableRequest::SetAutomaticPlayPaused { .. }
        )
    }

    pub fn is_replacing_events(&self) -> bool {
        matches!(
            self,
            TableRequest::RestartBattle { .. } | TableRequest::GoBackToStep { .. }
        )
    }

    pub fn label(&self) -> Option<&'static str> {
        match self {
            TableRequest::RestartBattle { .. } => Some("Starting over"),
            TableRequest::GoBackToStep { .. } => Some("Going back"),
            TableRequest::SetController { .. }
            | TableRequest::ReleaseCombatant { .. }
            | TableRequest::AnswerClaim { .. } => Some("Who controls a combatant"),
            TableRequest::SetConcealed { .. } => Some("Who the players see"),
            TableRequest::SetClaiming { .. }
            | TableRequest::SetHitPointsVisible { .. }
            | TableRequest::SetPlayersMoveFreely { .. } => Some("A room option"),
            TableRequest::SetBattlefield { .. } => Some("The battlefield"),
            TableRequest::PlaceMap { .. } | TableRequest::RemoveMap => Some("The map"),
            TableRequest::DrawStroke { .. }
            | TableRequest::EraseStrokes { .. }
            | TableRequest::ClearStrokes => Some("The drawing"),
            TableRequest::AddScene { .. }
            | TableRequest::RenameScene { .. }
            | TableRequest::RemoveScene { .. } => Some("The list of scenes"),
            TableRequest::SwitchScene { .. } => Some("The change of scene"),
            TableRequest::SetCurtain { .. } => Some("The curtain"),
            _ => None,
        }
    }
}
