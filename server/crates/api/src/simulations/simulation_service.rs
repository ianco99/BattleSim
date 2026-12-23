use std::num::NonZeroUsize;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use rayon::{ThreadPool, ThreadPoolBuildError, ThreadPoolBuilder};
use rules::combat::Battle;
use rules::dice::DiceRoller;
use tactics::simulation::{BattleSimulator, BattleSource, SimulationReport};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::task;

use crate::ApiError;
use crate::simulations::{BattleSnapshot, SimulationDraft, SimulationView};

pub struct SimulationService {
    thread_pool: Arc<ThreadPool>,
    running_simulations: Arc<Semaphore>,
}

impl SimulationService {
    pub const MOST_BATTLES: u32 = 1000;
    const TIME_TO_START_BATTLES: Duration = Duration::from_secs(10);
    const THREADS_LEFT_FOR_ROOMS: usize = 1;

    pub fn create() -> Result<SimulationService, ThreadPoolBuildError> {
        let available_threads: usize = match thread::available_parallelism() {
            Ok(thread_count) => thread_count.get(),
            Err(_) => NonZeroUsize::MIN.get(),
        };
        let thread_count: usize = available_threads
            .saturating_sub(SimulationService::THREADS_LEFT_FOR_ROOMS)
            .max(NonZeroUsize::MIN.get());
        let thread_pool: ThreadPool = ThreadPoolBuilder::new()
            .num_threads(thread_count)
            .thread_name(|thread_index: usize| format!("simulation-{thread_index}"))
            .build()?;
        Ok(SimulationService {
            thread_pool: Arc::new(thread_pool),
            running_simulations: Arc::new(Semaphore::new(1)),
        })
    }

    pub fn check(draft: SimulationDraft) -> Result<(), ApiError> {
        if (1..=SimulationService::MOST_BATTLES).contains(&draft.battle_count) {
            return Ok(());
        }
        Err(ApiError::invalid_input(format!(
            "Simulate between 1 and {} battles",
            SimulationService::MOST_BATTLES
        )))
    }

    pub async fn run(
        &self,
        snapshot: BattleSnapshot,
        draft: SimulationDraft,
    ) -> Result<SimulationView, ApiError> {
        let permit: OwnedSemaphorePermit = Arc::clone(&self.running_simulations)
            .try_acquire_owned()
            .map_err(|_| ApiError::Conflict {
                message: String::from("Another simulation is running. Try again in a moment"),
            })?;
        let thread_pool: Arc<ThreadPool> = Arc::clone(&self.thread_pool);
        let view: SimulationView = task::spawn_blocking(move || {
            let view: SimulationView =
                thread_pool.install(|| SimulationService::simulate(&snapshot, draft));
            drop(permit);
            view
        })
        .await
        .map_err(ApiError::internal)?;
        if view.interrupted_count > 0 {
            tracing::warn!(
                interrupted_count = view.interrupted_count,
                "simulated battles stopped at a rule"
            );
        }
        Ok(view)
    }

    fn simulate(snapshot: &BattleSnapshot, draft: SimulationDraft) -> SimulationView {
        let first_seed: u64 = rand::random();
        let last_start: Instant = Instant::now() + SimulationService::TIME_TO_START_BATTLES;
        let report: SimulationReport =
            BattleSimulator::new(draft.battle_count, first_seed, last_start).run(snapshot);
        let battle: Battle = snapshot.create_battle(DiceRoller::seeded(first_seed));
        SimulationView::create(&report, &battle)
    }
}
