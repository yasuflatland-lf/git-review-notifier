use pr_nudger_application::{tick::Tick, update_schedule::UpdateSchedule};
use pr_nudger_domain::time::Timestamp;
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

pub(crate) struct UpdateRunner {
    schedule: Option<Mutex<UpdateSchedule>>,
    announce_requested: AtomicBool,
}

impl UpdateRunner {
    pub(crate) fn new(enabled: bool, now: Timestamp) -> Self {
        Self {
            schedule: enabled.then(|| Mutex::new(UpdateSchedule::starting_at(now))),
            announce_requested: AtomicBool::new(false),
        }
    }

    pub(crate) fn is_enabled(&self) -> bool {
        self.schedule.is_some()
    }

    pub(crate) fn due(&self, tick: Tick) -> bool {
        self.schedule
            .as_ref()
            .is_some_and(|schedule| schedule.lock().unwrap().on_tick(tick))
    }

    pub(crate) fn finished(&self, succeeded: bool, now: Timestamp) {
        if let Some(schedule) = &self.schedule {
            schedule.lock().unwrap().on_finished(succeeded, now);
        }
    }

    pub(crate) fn request_announcement(&self) {
        self.announce_requested.store(true, Ordering::Relaxed);
    }

    pub(crate) fn take_announcement_request(&self) -> bool {
        self.announce_requested.swap(false, Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_disabled_runner_is_never_due() {
        let runner = UpdateRunner::new(false, Timestamp::new(0));
        assert!(!runner.is_enabled());
        assert!(!runner.due(Tick {
            now: Timestamp::new(10_000),
            online: true
        }));
    }

    #[test]
    fn an_announcement_request_is_taken_once() {
        let runner = UpdateRunner::new(true, Timestamp::new(0));
        assert!(!runner.take_announcement_request());
        runner.request_announcement();
        assert!(runner.take_announcement_request());
        assert!(!runner.take_announcement_request());
    }
}
