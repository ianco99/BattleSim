use std::collections::BTreeMap;

use rules::combatants::{CombatantID, SideID};
use serde::{Deserialize, Serialize};

use crate::tables::{
    BattlefieldSettings, ClaimRequest, CombatantController, CombatantRecord, MapPlacement,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableSettings {
    pub battlefield: BattlefieldSettings,
    pub map_placement: Option<MapPlacement>,
    pub records_by_combatant_id: BTreeMap<CombatantID, CombatantRecord>,
    pub claim_requests: Vec<ClaimRequest>,
    pub next_claim_id: u32,
    pub is_claiming_enabled: bool,
    pub are_hit_points_visible: bool,
    pub is_automatic_play_paused: bool,
    pub scene_id: u32,
    pub scene_name: String,
    pub next_scene_id: u32,
    pub is_curtain_drawn: bool,
    pub can_players_move_freely: bool,
}

impl Default for TableSettings {
    fn default() -> TableSettings {
        TableSettings {
            battlefield: BattlefieldSettings::DEFAULT,
            map_placement: None,
            records_by_combatant_id: BTreeMap::new(),
            claim_requests: Vec::new(),
            next_claim_id: 0,
            is_claiming_enabled: false,
            are_hit_points_visible: false,
            is_automatic_play_paused: false,
            scene_id: TableSettings::FIRST_SCENE_ID,
            scene_name: TableSettings::FIRST_SCENE_NAME.to_string(),
            next_scene_id: TableSettings::FIRST_SCENE_ID + 1,
            is_curtain_drawn: false,
            can_players_move_freely: true,
        }
    }
}

impl TableSettings {
    const PARTY_SIDE: u32 = 0;
    const ENEMY_SIDE: u32 = 1;
    const FIRST_SCENE_ID: u32 = 0;
    const FIRST_SCENE_NAME: &'static str = "First scene";

    pub fn party_side_id() -> SideID {
        SideID::new(TableSettings::PARTY_SIDE)
    }

    pub fn side_name(side_id: SideID) -> String {
        match side_id.value() {
            TableSettings::PARTY_SIDE => "the party".to_string(),
            TableSettings::ENEMY_SIDE => "the enemies".to_string(),
            value => format!("side {}", value + 1),
        }
    }

    pub fn with_live_parts_of(&self, current_settings: &TableSettings) -> TableSettings {
        TableSettings {
            claim_requests: current_settings.claim_requests.clone(),
            next_claim_id: current_settings.next_claim_id,
            is_automatic_play_paused: current_settings.is_automatic_play_paused,
            ..self.clone()
        }
    }

    pub fn controller_of(&self, combatant_id: CombatantID) -> CombatantController {
        match self.records_by_combatant_id.get(&combatant_id) {
            Some(record) => record.controller,
            None => CombatantController::default(),
        }
    }

    pub fn is_playing_automatically(&self, combatant_id: CombatantID) -> bool {
        !self.is_automatic_play_paused
            && self.controller_of(combatant_id) == CombatantController::Automatic
    }

    pub fn is_concealed(&self, combatant_id: CombatantID) -> bool {
        match self.records_by_combatant_id.get(&combatant_id) {
            Some(record) => record.is_concealed,
            None => false,
        }
    }

    pub fn record_mut(&mut self, combatant_id: CombatantID) -> &mut CombatantRecord {
        self.records_by_combatant_id
            .entry(combatant_id)
            .or_default()
    }
}
