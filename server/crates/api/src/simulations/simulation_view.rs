use rules::combat::Battle;
use rules::combatants::{CombatantID, SideID};
use serde::Serialize;
use tactics::simulation::SimulationReport;
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct SimulationView {
    pub battle_count: u32,
    pub average_round_count: f64,
    pub sides: Vec<SideChances>,
    pub nobody_left_count: u32,
    pub undecided_count: u32,
    pub interrupted_count: u32,
    pub combatants: Vec<CombatantChances>,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct SideChances {
    pub side_id: SideID,
    pub win_count: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct CombatantChances {
    pub combatant_id: CombatantID,
    pub side_id: SideID,
    pub name: String,
    pub standing_count: u32,
    pub death_count: u32,
    pub average_hit_points: f64,
    pub maximum_hit_points: u32,
}

impl SimulationView {
    pub fn create(report: &SimulationReport, battle: &Battle) -> SimulationView {
        let mut sides: Vec<SideChances> = Vec::new();
        let mut combatants: Vec<CombatantChances> = Vec::new();
        for combatant in battle.combatants() {
            let side_id: SideID = combatant.side_id();
            if !sides
                .iter()
                .any(|side: &SideChances| side.side_id == side_id)
            {
                sides.push(SideChances {
                    side_id,
                    win_count: report
                        .win_count_by_side_id
                        .get(&side_id)
                        .copied()
                        .unwrap_or_default(),
                });
            }
            if let Some(tally) = report.tally_by_combatant_id.get(&combatant.id()) {
                combatants.push(CombatantChances {
                    combatant_id: combatant.id(),
                    side_id,
                    name: combatant.name().to_string(),
                    standing_count: tally.standing_count,
                    death_count: tally.death_count,
                    average_hit_points: report.average(tally.remaining_hit_points_total),
                    maximum_hit_points: combatant.hit_points().maximum(),
                });
            }
        }
        sides.sort_by_key(|side: &SideChances| side.side_id);
        SimulationView {
            battle_count: report.battle_count,
            average_round_count: report.average_round_count(),
            sides,
            nobody_left_count: report.nobody_left_count,
            undecided_count: report.undecided_count,
            interrupted_count: report.interrupted_count,
            combatants,
        }
    }
}
