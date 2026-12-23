use std::collections::BTreeMap;

use rules::combat::Battle;
use rules::combatants::CombatantID;

use crate::simulation::{BattleEnding, CombatantTally};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BattleOutcome {
    pub ending: BattleEnding,
    pub round_count: u32,
    pub tally_by_combatant_id: BTreeMap<CombatantID, CombatantTally>,
}

impl BattleOutcome {
    pub fn of(battle: &Battle, ending: BattleEnding) -> BattleOutcome {
        let mut tally_by_combatant_id: BTreeMap<CombatantID, CombatantTally> = BTreeMap::new();
        for combatant in battle.combatants() {
            tally_by_combatant_id.insert(combatant.id(), CombatantTally::of(combatant));
        }
        BattleOutcome {
            ending,
            round_count: battle.round(),
            tally_by_combatant_id,
        }
    }
}
