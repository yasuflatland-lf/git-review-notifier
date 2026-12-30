use crate::session::{SyncFailure, SyncOutcome};
use grn_domain::time::Timestamp;

const SYNC_INTERVAL_MS: i64 = 60_000;
const PANEL_INTERVAL_MS: i64 = 15_000;
const MAX_BACKOFF_MS: i64 = 15 * 60_000;
const BANNER_THRESHOLD: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    Timer,
    Wake,
    NetworkBack,
    PanelOpened,
    Refresh,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Start,
    Skip,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NextRun {
    At(Timestamp),
    WhenLoggedIn,
}

impl NextRun {
    fn after(now: Timestamp, delay_ms: i64) -> Self {
        Self::At(retry_at(now, delay_ms))
    }
}

fn retry_at(now: Timestamp, delay_ms: i64) -> Timestamp {
    Timestamp::new(now.millis().saturating_add(delay_ms))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Idle,
    Running,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SyncSchedule {
    phase: Phase,
    last_finished: Option<Timestamp>,
    rate_limit_reset: Option<Timestamp>,
    transient_failures_since_success: u32,
    visible_failure: Option<SyncFailure>,
}

impl SyncSchedule {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn on_trigger(&mut self, trigger: Trigger, now: Timestamp) -> Decision {
        if self.phase == Phase::Running {
            return Decision::Skip;
        }

        if trigger == Trigger::PanelOpened {
            let recent = self.last_finished.is_some_and(|finished| {
                let elapsed = now.millis().saturating_sub(finished.millis());
                (0..PANEL_INTERVAL_MS).contains(&elapsed)
            });
            if recent || self.rate_limit_reset.is_some_and(|reset| now < reset) {
                return Decision::Skip;
            }
        }

        self.phase = Phase::Running;
        Decision::Start
    }

    pub fn on_finished(&mut self, outcome: &SyncOutcome, now: Timestamp) -> NextRun {
        self.phase = Phase::Idle;
        self.last_finished = Some(now);
        let waiting = self.rate_limit_reset.take().filter(|reset| now < *reset);

        let SyncOutcome::Failed(failure) = outcome else {
            self.transient_failures_since_success = 0;
            self.visible_failure = None;
            return NextRun::after(now, SYNC_INTERVAL_MS);
        };

        let (next, visible) = match failure {
            SyncFailure::Offline | SyncFailure::GitHubFailing => {
                let earlier_failures = self.transient_failures_since_success;
                self.transient_failures_since_success = earlier_failures.saturating_add(1);
                let delay = SYNC_INTERVAL_MS
                    .saturating_mul(2_i64.saturating_pow(earlier_failures))
                    .min(MAX_BACKOFF_MS);
                let retry = retry_at(now, delay);
                self.rate_limit_reset = waiting;
                (
                    NextRun::At(waiting.map_or(retry, |reset| reset.max(retry))),
                    self.transient_failures_since_success >= BANNER_THRESHOLD,
                )
            }
            SyncFailure::RateLimited(reset) => {
                self.rate_limit_reset = Some(*reset);
                let next = if now < *reset {
                    NextRun::At(*reset)
                } else {
                    NextRun::after(now, SYNC_INTERVAL_MS)
                };
                (next, true)
            }
            SyncFailure::LoginExpired | SyncFailure::LoginRevoked => (NextRun::WhenLoggedIn, true),
        };
        if visible {
            self.visible_failure = Some(failure.clone());
        }
        next
    }

    pub fn visible_failure(&self) -> Option<&SyncFailure> {
        self.visible_failure.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Decision::{Skip, Start};
    use NextRun::{At, WhenLoggedIn};
    use SyncFailure::{GitHubFailing, LoginExpired, LoginRevoked, Offline, RateLimited};
    use SyncOutcome::{Failed, Succeeded};
    use Trigger::{NetworkBack, PanelOpened, Refresh, Timer, Wake};

    const TRIGGERS: [Trigger; 5] = [Timer, Wake, NetworkBack, PanelOpened, Refresh];

    fn at(ms: i64) -> Timestamp {
        Timestamp::new(ms)
    }

    #[derive(Clone, Default)]
    struct Expected {
        last_finished: Option<i64>,
        pending_reset: Option<i64>,
        transient_failures: u32,
        banner: Option<SyncFailure>,
    }

    impl Expected {
        fn finish(&mut self, outcome: &SyncOutcome, now: i64) -> NextRun {
            self.last_finished = Some(now);
            match outcome {
                Succeeded => {
                    self.pending_reset = None;
                    self.transient_failures = 0;
                    self.banner = None;
                    At(at(now + 60_000))
                }
                Failed(failure @ (Offline | GitHubFailing)) => {
                    let backoff = (60_000 * 2_i64.pow(self.transient_failures)).min(900_000);
                    self.transient_failures += 1;
                    if self.transient_failures >= 3 {
                        self.banner = Some(failure.clone());
                    }
                    self.pending_reset = self.pending_reset.filter(|&reset| reset > now);
                    At(at((now + backoff).max(self.pending_reset.unwrap_or(now))))
                }
                Failed(RateLimited(reset)) => {
                    self.pending_reset = Some(reset.millis());
                    self.banner = Some(RateLimited(*reset));
                    if now < reset.millis() {
                        At(*reset)
                    } else {
                        At(at(now + 60_000))
                    }
                }
                Failed(failure @ (LoginExpired | LoginRevoked)) => {
                    self.pending_reset = None;
                    self.banner = Some(failure.clone());
                    WhenLoggedIn
                }
            }
        }

        fn panel_opened(&self, time: i64) -> Decision {
            let recent = self
                .last_finished
                .is_some_and(|last| (0..15_000).contains(&(time - last)));
            if recent || self.pending_reset.is_some_and(|reset| time < reset) {
                Skip
            } else {
                Start
            }
        }
    }

    fn check_round(
        schedule: &mut SyncSchedule,
        expected: &mut Expected,
        history: &[(i64, SyncOutcome)],
    ) {
        let &(now, ref outcome) = history.last().unwrap();
        assert_eq!(schedule.on_trigger(Refresh, at(now)), Start, "{history:?}");
        for trigger in TRIGGERS {
            for time in [now - 1, now, now + 1_000_000] {
                assert_eq!(
                    schedule.on_trigger(trigger, at(time)),
                    Skip,
                    "{history:?}, running, {trigger:?} at {time}"
                );
            }
        }

        let next = expected.finish(outcome, now);
        assert_eq!(schedule.on_finished(outcome, at(now)), next, "{history:?}");
        assert_eq!(
            schedule.visible_failure(),
            expected.banner.as_ref(),
            "{history:?}"
        );

        for trigger in [Timer, Wake, NetworkBack, Refresh] {
            assert_eq!(
                schedule.clone().on_trigger(trigger, at(now)),
                Start,
                "{history:?}, idle, {trigger:?} at {now}"
            );
        }
        let check_panel = |time| {
            assert_eq!(
                schedule.clone().on_trigger(PanelOpened, at(time)),
                expected.panel_opened(time),
                "{history:?}, PanelOpened at {time}"
            );
        };
        for time in [now - 1, now, now + 14_999, now + 15_000] {
            check_panel(time);
        }
        if let Some(reset) = expected.pending_reset {
            check_panel(reset - 1);
            check_panel(reset);
        }
    }

    fn walk(
        schedule: &SyncSchedule,
        expected: &Expected,
        history: &mut Vec<(i64, SyncOutcome)>,
        now: i64,
    ) {
        for outcome in [
            Succeeded,
            Failed(Offline),
            Failed(GitHubFailing),
            Failed(LoginExpired),
            Failed(LoginRevoked),
            Failed(RateLimited(at(now - 1))),
            Failed(RateLimited(at(now))),
            Failed(RateLimited(at(now + 10_000))),
            Failed(RateLimited(at(now + 2_000_000))),
        ] {
            history.push((now, outcome));
            let mut branch = schedule.clone();
            let mut model = expected.clone();
            check_round(&mut branch, &mut model, history);
            if history.len() < 4 {
                for step in [-30_000, 0, 20_000, 1_000_000] {
                    walk(&branch, &model, history, now + step);
                }
            }
            history.pop();
        }
    }

    #[test]
    fn every_short_history_follows_the_schedule_rules() {
        let schedule = SyncSchedule::new();
        let now = 5_000_000;
        assert_eq!(schedule.visible_failure(), None, "empty history");
        for trigger in TRIGGERS {
            assert_eq!(
                schedule.clone().on_trigger(trigger, at(now)),
                Start,
                "empty history, trigger {trigger:?}"
            );
        }
        walk(&schedule, &Expected::default(), &mut Vec::new(), now);
    }

    #[test]
    fn transient_failures_double_the_wait_until_the_cap_and_recover() {
        for failure in [Offline, GitHubFailing] {
            let mut schedule = SyncSchedule::new();
            let mut now = 1_000;
            for (delay, visible) in [
                (60_000, false),
                (120_000, false),
                (240_000, true),
                (480_000, true),
                (900_000, true),
                (900_000, true),
            ] {
                assert_eq!(schedule.on_trigger(Timer, at(now)), Start);
                now += 500;
                let next = schedule.on_finished(&Failed(failure.clone()), at(now));
                now += delay;
                assert_eq!(next, At(at(now)));
                assert_eq!(schedule.visible_failure(), visible.then_some(&failure));
            }

            // A sync with some missing pull request details also reports Succeeded.
            assert_eq!(schedule.on_trigger(Timer, at(now)), Start);
            assert_eq!(
                schedule.on_finished(&Succeeded, at(now)),
                At(at(now + 60_000))
            );
            assert_eq!(schedule.visible_failure(), None);
            assert_eq!(schedule.on_trigger(Refresh, at(now)), Start);
            assert_eq!(
                schedule.on_finished(&Failed(failure), at(now)),
                At(at(now + 60_000))
            );
            assert_eq!(schedule.visible_failure(), None);
        }
    }

    #[test]
    fn rate_limits_and_login_failures_preserve_the_transient_failure_count() {
        let mut schedule = SyncSchedule::new();
        let limit = RateLimited(at(900_000));
        for (outcome, next, banner) in [
            (Failed(limit.clone()), At(at(900_000)), Some(limit.clone())),
            (Failed(Offline), At(at(900_000)), Some(limit.clone())),
            (Failed(GitHubFailing), At(at(900_000)), Some(limit.clone())),
            (Failed(LoginRevoked), WhenLoggedIn, Some(LoginRevoked)),
            (Failed(Offline), At(at(241_000)), Some(Offline)),
            (Succeeded, At(at(61_000)), None),
            (Failed(LoginExpired), WhenLoggedIn, Some(LoginExpired)),
            (Failed(Offline), At(at(61_000)), Some(LoginExpired)),
            (Failed(limit.clone()), At(at(900_000)), Some(limit.clone())),
            (Failed(Offline), At(at(900_000)), Some(limit)),
            (Failed(GitHubFailing), At(at(900_000)), Some(GitHubFailing)),
        ] {
            assert_eq!(schedule.on_trigger(Refresh, at(1_000)), Start);
            assert_eq!(
                schedule.on_finished(&outcome, at(1_000)),
                next,
                "{outcome:?}"
            );
            assert_eq!(schedule.visible_failure(), banner.as_ref(), "{outcome:?}");
        }
    }

    #[test]
    fn seventy_transient_failures_stay_at_the_cap() {
        let mut schedule = SyncSchedule::new();
        for round in 1..=70 {
            let now = round * 1_000;
            assert_eq!(schedule.on_trigger(Timer, at(now)), Start);
            let next = schedule.on_finished(&Failed(Offline), at(now));
            if round >= 5 {
                assert_eq!(next, At(at(now + 900_000)), "round {round}");
            }
        }
    }

    #[test]
    fn the_last_representable_time_saturates() {
        let mut schedule = SyncSchedule::new();
        let now = Timestamp::new(i64::MAX);
        assert_eq!(schedule.on_trigger(Timer, now), Start);
        assert_eq!(schedule.on_finished(&Succeeded, now), At(now));
        assert_eq!(schedule.on_trigger(PanelOpened, now), Skip);
    }
}
