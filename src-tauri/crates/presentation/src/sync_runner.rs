use crate::generation::Generation;
#[cfg(test)]
use pr_nudger_application::sync_schedule::NextRun;
use pr_nudger_application::{
    ports::Clock,
    session::{SyncFailure, SyncOutcome},
    sync_schedule::{Decision, SyncSchedule, Trigger},
    tick::Tick,
};
use pr_nudger_domain::time::Timestamp;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU64, Ordering},
};
use tokio::sync::mpsc;

pub struct SyncRunner {
    schedule: Mutex<SyncSchedule>,
    generation: Generation,
    runs: mpsc::UnboundedSender<u64>,
    clock: Arc<dyn Clock>,
    // A new run can start in the same generation while the last one still publishes.
    completions: AtomicU64,
}

impl SyncRunner {
    pub fn new(clock: Arc<dyn Clock>) -> (Self, mpsc::UnboundedReceiver<u64>) {
        let (runs, rx) = mpsc::unbounded_channel();
        (
            Self {
                schedule: Mutex::new(SyncSchedule::starting_at(clock.now())),
                generation: Generation::default(),
                runs,
                clock,
                completions: AtomicU64::new(0),
            },
            rx,
        )
    }

    pub fn trigger(&self, trigger: Trigger) {
        let mut schedule = self.schedule.lock().unwrap();
        if schedule.on_trigger(trigger, self.clock.now()) == Decision::Start {
            let _ = self.runs.send(self.generation.current());
        }
    }

    // Check the due time and admit the run together. A sync can finish between ticks.
    pub fn tick(&self, previous: Option<Tick>, current: Tick) {
        let mut schedule = self.schedule.lock().unwrap();
        if schedule.on_tick(previous, current) == Decision::Start {
            let _ = self.runs.send(self.generation.current());
        }
    }

    /// Replaces the schedule with one that waits for a login and makes queued and running syncs stale.
    pub fn reset(&self) {
        let mut schedule = self.schedule.lock().unwrap();
        *schedule = SyncSchedule::waiting_for_login();
        self.generation.advance();
    }

    pub fn is_current(&self, generation: u64) -> bool {
        self.generation.is_current(generation)
    }

    /// Ends a run in the schedule and returns the failure to show. Does nothing for a stale run.
    pub fn finished(
        &self,
        generation: u64,
        outcome: &SyncOutcome,
        now: Timestamp,
    ) -> Option<SyncFailure> {
        let mut schedule = self.schedule.lock().unwrap();
        if !self.is_current(generation) {
            return None;
        }
        schedule.on_finished(outcome, now);
        self.completions.fetch_add(1, Ordering::Relaxed);
        schedule.visible_failure().cloned()
    }

    /// Ends the run as a GitHub failure when dropped before `finished` was called for it.
    pub fn guard(&self, generation: u64) -> RunGuard<'_> {
        RunGuard {
            runner: self,
            generation,
            completions: self.completions.load(Ordering::Relaxed),
        }
    }

    #[cfg(test)]
    pub fn next_run(&self) -> NextRun {
        self.schedule.lock().unwrap().next_run()
    }

    #[cfg(test)]
    pub fn generation(&self) -> u64 {
        self.generation.current()
    }
}

/// Ends the run in the schedule when `run_sync` is left without reaching `on_finished`.
pub struct RunGuard<'a> {
    runner: &'a SyncRunner,
    generation: u64,
    completions: u64,
}

impl Drop for RunGuard<'_> {
    fn drop(&mut self) {
        let Ok(mut schedule) = self.runner.schedule.lock() else {
            return;
        };
        if !self.runner.is_current(self.generation)
            || self.completions != self.runner.completions.load(Ordering::Relaxed)
        {
            return;
        }
        let now = self.runner.clock.now();
        schedule.on_finished(&SyncOutcome::Failed(SyncFailure::GitHubFailing), now);
        drop(schedule);
        tracing::warn!("Sync stopped without a result");
    }
}

#[test]
fn a_reset_makes_queued_runs_stale() {
    let ports = pr_nudger_application::testing::Doubles::default().ports();
    let (runner, mut runs) = SyncRunner::new(ports.clock);
    runner.trigger(Trigger::Refresh);
    runner.reset();
    let generation = runs.try_recv().unwrap();
    assert!(!runner.is_current(generation));
    assert_eq!(
        runner.finished(generation, &SyncOutcome::Succeeded, Timestamp::new(0)),
        None
    );
    assert_eq!(runner.next_run(), NextRun::WhenLoggedIn);
}
