use rules::areas::{ActiveArea, AreaID, AreaMovement, AreaPlacement};
use rules::battlefields::AreaShape;
use rules::combat::Battle;
use rules::combatants::{Combatant, CombatantID, SideID};
use serde::Serialize;
use ts_rs::TS;

use crate::tables::{Audience, TableSettings};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct AreaView {
    pub id: AreaID,
    pub name: String,
    pub source_combatant_id: Option<CombatantID>,
    pub side_id: Option<SideID>,
    pub shape: AreaShape,
    pub placement: AreaPlacement,
    pub movement: Option<AreaMovement>,
    pub has_moved_this_turn: bool,
}

impl AreaView {
    pub fn all_in(battle: &Battle, settings: &TableSettings, audience: Audience) -> Vec<AreaView> {
        let mut area_views: Vec<AreaView> = Vec::new();
        for active_area in battle.active_areas() {
            let is_source_known: bool = audience == Audience::DungeonMaster
                || !settings.is_concealed(active_area.source().combatant_id);
            let does_give_its_source_away: bool = active_area.placement().source_space().is_some();
            if is_source_known || !does_give_its_source_away {
                area_views.push(AreaView::create(active_area, battle, is_source_known));
            }
        }
        area_views
    }

    fn create(active_area: &ActiveArea, battle: &Battle, is_source_known: bool) -> AreaView {
        let source_combatant_id: CombatantID = active_area.source().combatant_id;
        AreaView {
            id: active_area.id(),
            name: battle
                .action_option_name(source_combatant_id, active_area.source().action_option)
                .to_string(),
            source_combatant_id: is_source_known.then_some(source_combatant_id),
            side_id: battle
                .combatant(source_combatant_id)
                .filter(|_| is_source_known)
                .map(Combatant::side_id),
            shape: active_area.shape(),
            placement: active_area.placement(),
            movement: active_area.lasting_area().movement,
            has_moved_this_turn: active_area.has_moved_this_turn(),
        }
    }
}
