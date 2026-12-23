use std::collections::BTreeSet;

use rules::combat::Battle;
use rules::combatants::CombatantID;

#[derive(Clone, Debug)]
pub(crate) struct TurnEnd {
    round: u32,
    combatant_id: CombatantID,
    asked_legendary_ids: BTreeSet<CombatantID>,
}

impl TurnEnd {
    pub fn of(battle: &Battle, combatant_id: CombatantID) -> TurnEnd {
        TurnEnd {
            round: battle.round(),
            combatant_id,
            asked_legendary_ids: BTreeSet::new(),
        }
    }

    pub fn is_of(&self, battle: &Battle, combatant_id: CombatantID) -> bool {
        self.round == battle.round() && self.combatant_id == combatant_id
    }

    pub fn ask(&mut self, legendary_id: CombatantID) -> bool {
        self.asked_legendary_ids.insert(legendary_id)
    }
}
