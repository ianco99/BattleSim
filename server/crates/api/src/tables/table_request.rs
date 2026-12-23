use rules::battlefields::Position;
use rules::combat::{DungeonMasterCommand, Intent};
use rules::combatants::{CombatantID, SideID};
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
    RewindSteps {
        step_count: u32,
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
    DrawStroke {
        shape: StrokeDraft,
    },
    EraseStrokes {
        stroke_ids: Vec<u32>,
    },
    ClearStrokes,
}
