use std::time::Instant;

use rayon::iter::{IntoParallelIterator, ParallelIterator};
use rules::combat::{Battle, BattlePhase, RuleViolation};
use rules::dice::DiceRoller;

use crate::AutomaticPlayer;
use crate::simulation::{BattleEnding, BattleOutcome, BattleSource, SimulationReport};

#[derive(Clone, Copy, Debug)]
pub struct BattleSimulator {
    battle_count: u32,
    first_seed: u64,
    last_start: Instant,
}

impl BattleSimulator {
    const MOST_ROUNDS: u32 = 50;

    pub fn new(battle_count: u32, first_seed: u64, last_start: Instant) -> BattleSimulator {
        BattleSimulator {
            battle_count,
            first_seed,
            last_start,
        }
    }

    pub fn run(&self, battle_source: &dyn BattleSource) -> SimulationReport {
        (0..self.battle_count)
            .into_par_iter()
            .filter_map(|battle_index: u32| self.simulate(battle_source, battle_index))
            .fold(SimulationReport::default, SimulationReport::including)
            .reduce(SimulationReport::default, SimulationReport::merged_with)
    }

    fn simulate(
        &self,
        battle_source: &dyn BattleSource,
        battle_index: u32,
    ) -> Option<BattleOutcome> {
        if Instant::now() > self.last_start {
            return None;
        }

        let seed: u64 = self.first_seed.wrapping_add(u64::from(battle_index));
        let mut battle: Battle = battle_source.create_battle(DiceRoller::seeded(seed));
        let ending: BattleEnding = match BattleSimulator::play(&mut battle) {
            Ok(()) => BattleEnding::of(battle.phase()),
            Err(_) => BattleEnding::Interrupted,
        };
        Some(BattleOutcome::of(&battle, ending))
    }

    fn play(battle: &mut Battle) -> Result<(), RuleViolation> {
        if battle.phase() == BattlePhase::Setup {
            battle.start()?;
        }
        let last_round: u32 = battle.round() + BattleSimulator::MOST_ROUNDS;
        AutomaticPlayer::default().play_until(battle, last_round)
    }
}
