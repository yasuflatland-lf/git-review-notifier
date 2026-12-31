use crate::tick::Tick;
use grn_domain::time::{Millis, Timestamp};

const FIRST_CHECK: Millis = Millis::new(10_000);
const CHECK_INTERVAL: Millis = Millis::new(24 * 60 * 60_000);
const RETRY_DELAY: Millis = Millis::new(60 * 60_000);

enum Phase {
    Waiting(Timestamp),
    Running,
}

pub struct UpdateSchedule {
    phase: Phase,
}

impl UpdateSchedule {
    pub fn starting_at(now: Timestamp) -> Self {
        Self {
            phase: Phase::Waiting(now.plus(FIRST_CHECK)),
        }
    }

    pub fn on_tick(&mut self, tick: Tick) -> bool {
        let Phase::Waiting(due) = self.phase else {
            return false;
        };
        if !tick.online {
            return false;
        }
        // A longer wait means the clock moved back.
        if (Millis::new(1)..=CHECK_INTERVAL).contains(&due.since(tick.now)) {
            return false;
        }
        self.phase = Phase::Running;
        true
    }

    pub fn on_finished(&mut self, succeeded: bool, now: Timestamp) {
        let delay = if succeeded {
            CHECK_INTERVAL
        } else {
            RETRY_DELAY
        };
        self.phase = Phase::Waiting(now.plus(delay));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tick(ms: i64, online: bool) -> Tick {
        Tick {
            now: Timestamp::new(ms),
            online,
        }
    }

    #[test]
    fn the_first_check_waits_ten_seconds_and_checks_never_overlap() {
        let mut schedule = UpdateSchedule::starting_at(Timestamp::new(500));
        assert!(!schedule.on_tick(tick(10_499, true)));
        assert!(schedule.on_tick(tick(10_500, true)));
        assert!(!schedule.on_tick(tick(10_501, true)));
        assert!(!schedule.on_tick(tick(i64::MAX, true)));
    }

    #[test]
    fn the_next_wait_starts_when_the_check_finishes() {
        for (succeeded, delay) in [(true, 86_400_000), (false, 3_600_000)] {
            let mut schedule = UpdateSchedule::starting_at(Timestamp::new(0));
            assert!(schedule.on_tick(tick(10_000, true)));
            schedule.on_finished(succeeded, Timestamp::new(12_000));
            let due = 12_000 + delay;
            assert!(!schedule.on_tick(tick(due - 1, true)));
            assert!(schedule.on_tick(tick(due, true)));
        }
    }

    #[test]
    fn an_overdue_check_starts_on_the_first_online_tick() {
        let mut schedule = UpdateSchedule::starting_at(Timestamp::new(0));
        assert!(!schedule.on_tick(tick(10_000, false)));
        assert!(schedule.on_tick(tick(10_001, true)));

        schedule.on_finished(true, Timestamp::new(11_000));
        assert!(schedule.on_tick(tick(300_000_000, true)));
    }

    #[test]
    fn a_clock_change_must_put_the_due_time_more_than_a_day_ahead() {
        for rollback in [1, 2 * 86_400_000] {
            let mut schedule = UpdateSchedule::starting_at(Timestamp::new(0));
            assert!(schedule.on_tick(tick(10_000, true)));
            schedule.on_finished(true, Timestamp::new(12_000));
            assert!(!schedule.on_tick(tick(12_000 - rollback, false)));
            assert!(!schedule.on_tick(tick(12_000, true)));
            assert!(schedule.on_tick(tick(12_000 - rollback, true)));
        }
    }

    #[test]
    fn time_arithmetic_saturates_at_the_clock_limits() {
        let mut schedule = UpdateSchedule::starting_at(Timestamp::new(i64::MAX - 1));
        assert!(!schedule.on_tick(tick(i64::MAX - 1, true)));
        assert!(schedule.on_tick(tick(i64::MAX, true)));
        schedule.on_finished(true, Timestamp::new(i64::MAX));
        assert!(schedule.on_tick(tick(i64::MIN, true)));
    }
}
