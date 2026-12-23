use std::collections::BTreeSet;

use rules::areas::AreaID;
use rules::combat::Battle;
use rules::combatants::{CombatantID, SideID};

use crate::tables::{Audience, TableSettings};

pub struct CombatantNames {
    names: Vec<(CombatantID, String)>,
    side_ids: BTreeSet<SideID>,
    area_names: Vec<(AreaID, String)>,
}

impl CombatantNames {
    const UNSEEN_NAME: &'static str = "Something unseen";

    pub fn of(battle: &Battle) -> CombatantNames {
        let mut names: Vec<(CombatantID, String)> = Vec::new();
        let mut side_ids: BTreeSet<SideID> = BTreeSet::new();
        for combatant in battle.combatants() {
            names.push((combatant.id(), combatant.name().to_string()));
            side_ids.insert(combatant.side_id());
        }
        for combatant in battle.away_combatants() {
            names.push((combatant.id(), combatant.name().to_string()));
            side_ids.insert(combatant.side_id());
        }
        names.sort_by_key(|(combatant_id, _)| std::cmp::Reverse(*combatant_id));

        let mut area_names: Vec<(AreaID, String)> = Vec::new();
        for active_area in battle.active_areas() {
            let name: &str = battle.action_option_name(
                active_area.source().combatant_id,
                active_area.source().action_option,
            );
            area_names.push((active_area.id(), name.to_string()));
        }
        area_names.reverse();
        CombatantNames {
            names,
            side_ids,
            area_names,
        }
    }

    pub fn known_to(
        battle: &Battle,
        settings: &TableSettings,
        audience: Audience,
    ) -> CombatantNames {
        let mut combatant_names: CombatantNames = CombatantNames::of(battle);
        if audience == Audience::Players {
            for (combatant_id, name) in &mut combatant_names.names {
                if settings.is_concealed(*combatant_id) {
                    *name = CombatantNames::UNSEEN_NAME.to_string();
                }
            }
        }
        combatant_names
    }

    pub fn fill_in(&self, text: &str) -> String {
        let mut filled_text: String = text.to_string();
        for side_id in self.side_ids.iter().rev() {
            filled_text = filled_text.replace(
                &format!("side {side_id}"),
                &TableSettings::side_name(*side_id),
            );
        }
        for (area_id, name) in &self.area_names {
            filled_text = filled_text
                .replace(&format!("Lasting area {area_id}"), name)
                .replace(&format!("lasting area {area_id}"), name);
        }
        for (combatant_id, name) in &self.names {
            filled_text = filled_text
                .replace(&format!("Combatant {combatant_id}"), name)
                .replace(&format!("combatant {combatant_id}"), name);
        }
        filled_text
    }
}
