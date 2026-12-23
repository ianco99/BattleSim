use std::collections::BTreeMap;

use rules::combatants::{CombatantID, SideID};

use crate::simulation::{BattleEnding, BattleOutcome, CombatantTally};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SimulationReport {
    pub battle_count: u32,
    pub round_count_total: u32,
    pub win_count_by_side_id: BTreeMap<SideID, u32>,
    pub nobody_left_count: u32,
    pub undecided_count: u32,
    pub interrupted_count: u32,
    pub tally_by_combatant_id: BTreeMap<CombatantID, CombatantTally>,
}

impl SimulationReport {
    pub fn including(mut self, outcome: BattleOutcome) -> SimulationReport {
        self.battle_count += 1;
        self.round_count_total += outcome.round_count;
        match outcome.ending {
            BattleEnding::Won { side_id } => {
                *self.win_count_by_side_id.entry(side_id).or_default() += 1;
            }
            BattleEnding::NobodyLeft => self.nobody_left_count += 1,
            BattleEnding::Undecided => self.undecided_count += 1,
            BattleEnding::Interrupted => self.interrupted_count += 1,
        }
        self.add_tallies(outcome.tally_by_combatant_id);
        self
    }

    pub fn merged_with(mut self, other: SimulationReport) -> SimulationReport {
        self.battle_count += other.battle_count;
        self.round_count_total += other.round_count_total;
        for (side_id, win_count) in other.win_count_by_side_id {
            *self.win_count_by_side_id.entry(side_id).or_default() += win_count;
        }
        self.nobody_left_count += other.nobody_left_count;
        self.undecided_count += other.undecided_count;
        self.interrupted_count += other.interrupted_count;
        self.add_tallies(other.tally_by_combatant_id);
        self
    }

    pub fn average_round_count(&self) -> f64 {
        self.average(self.round_count_total)
    }

    pub fn average(&self, total: u32) -> f64 {
        if self.battle_count == 0 {
            return 0.0;
        }
        f64::from(total) / f64::from(self.battle_count)
    }

    fn add_tallies(&mut self, tally_by_combatant_id: BTreeMap<CombatantID, CombatantTally>) {
        for (combatant_id, tally) in tally_by_combatant_id {
            self.tally_by_combatant_id
                .entry(combatant_id)
                .or_default()
                .add(tally);
        }
    }
}
