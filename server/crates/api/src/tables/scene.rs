use std::collections::BTreeSet;
use std::sync::Arc;

use rules::combatants::CombatantID;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::tables::{BattlefieldSettings, MapPlacement, Stroke, TableProblem};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub scene_id: u32,
    pub name: String,
    pub battlefield: BattlefieldSettings,
    pub map_placement: Option<MapPlacement>,
    pub strokes: Vec<Arc<Stroke>>,
    pub waiting_combatant_ids: BTreeSet<CombatantID>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SceneView {
    pub scene_id: u32,
    pub name: String,
    pub is_current: bool,
    pub waiting_combatant_count: usize,
}

impl Scene {
    const LONGEST_NAME: usize = 60;

    pub fn empty(scene_id: u32, name: String, battlefield: BattlefieldSettings) -> Scene {
        Scene {
            scene_id,
            name,
            battlefield,
            map_placement: None,
            strokes: Vec::new(),
            waiting_combatant_ids: BTreeSet::new(),
        }
    }

    pub fn read_name(name: &str) -> Result<String, TableProblem> {
        let trimmed_name: &str = name.trim();
        if trimmed_name.is_empty() || trimmed_name.chars().count() > Scene::LONGEST_NAME {
            return Err(TableProblem::SceneName {
                longest_name: Scene::LONGEST_NAME,
            });
        }
        Ok(trimmed_name.to_string())
    }
}
