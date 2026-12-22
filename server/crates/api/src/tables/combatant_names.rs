use rules::combat::Battle;
use rules::combatants::CombatantID;

use crate::tables::{Audience, TableSettings};

pub struct CombatantNames {
    names: Vec<(CombatantID, String)>,
}

impl CombatantNames {
    const UNSEEN_NAME: &'static str = "Something unseen";

    pub fn of(battle: &Battle) -> CombatantNames {
        let mut names: Vec<(CombatantID, String)> = Vec::new();
        for combatant in battle.combatants() {
            names.push((combatant.id(), combatant.name().to_string()));
        }
        names.reverse();
        CombatantNames { names }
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
        for (combatant_id, name) in &self.names {
            filled_text = filled_text
                .replace(&format!("Combatant {combatant_id}"), name)
                .replace(&format!("combatant {combatant_id}"), name);
        }
        filled_text
    }
}
