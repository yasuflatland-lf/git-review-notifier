use crate::tick::Tick;
use pr_nudger_domain::time::{Millis, Timestamp};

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
    use crate::testing::strategies;
    use proptest::{prelude::*, sample::select};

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

    #[derive(Clone, Debug)]
    enum Time {
        Absolute(i64),
        FromDue(i64),
    }

    #[derive(Clone, Debug)]
    enum Step {
        Tick(Time, bool),
        Finished(Time, bool),
    }

    fn step() -> impl Strategy<Value = Step> {
        let time = || {
            prop_oneof![
                any::<i64>().prop_map(Time::Absolute),
                select(vec![-86_400_001, -86_400_000, -1, 0, 1]).prop_map(Time::FromDue),
            ]
        };
        prop_oneof![
            (time(), any::<bool>()).prop_map(|(time, online)| Step::Tick(time, online)),
            (time(), any::<bool>()).prop_map(|(time, succeeded)| Step::Finished(time, succeeded)),
        ]
    }

    proptest! {
        #![proptest_config(strategies::config())]

        #[test]
        fn any_tick_sequence_follows_the_update_schedule(
            start in select(vec![0, 500, i64::MAX - 1]),
            steps in prop::collection::vec(step(), 1..=40),
        ) {
            let mut schedule = UpdateSchedule::starting_at(Timestamp::new(start));
            let max = i128::from(i64::MAX);
            let mut due = (i128::from(start) + 10_000).min(max);
            let mut running = false;
            for step in steps {
                let resolve = |time| match time {
                    Time::Absolute(ms) => ms,
                    Time::FromDue(offset) => (due + i128::from(offset)).clamp(i128::from(i64::MIN), max) as i64,
                };
                match step {
                    Step::Tick(time, online) => {
                        let now = resolve(time);
                        let starts = !running && online && !(1..=86_400_000).contains(&(due - i128::from(now)));
                        prop_assert_eq!(schedule.on_tick(tick(now, online)), starts);
                        running |= starts;
                    }
                    Step::Finished(time, succeeded) if running => {
                        let now = resolve(time);
                        schedule.on_finished(succeeded, Timestamp::new(now));
                        let delay = if succeeded { 86_400_000 } else { 3_600_000 };
                        due = (i128::from(now) + delay).min(max);
                        running = false;
                    }
                    Step::Finished(..) => {}
                }
            }
        }
    }
}
