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

    fn finished(outcome: SyncOutcome) -> SyncSchedule {
        let mut schedule = SyncSchedule::new();
        assert_eq!(schedule.on_trigger(Refresh, at(0)), Start);
        schedule.on_finished(&outcome, at(20_000));
        schedule
    }

    #[test]
    fn every_trigger_can_start_the_first_sync_and_blocks_all_others() {
        for first in TRIGGERS {
            let mut schedule = SyncSchedule::new();
            assert_eq!(schedule.visible_failure(), None);
            assert_eq!(schedule.on_trigger(first, at(0)), Start);
            for other in TRIGGERS {
                assert_eq!(schedule.on_trigger(other, at(60_000)), Skip);
            }
        }
    }

    #[test]
    fn only_panel_opening_checks_time_since_completion() {
        for outcome in [
            Succeeded,
            Failed(Offline),
            Failed(LoginExpired),
            Failed(RateLimited(at(21_000))),
        ] {
            let schedule = finished(outcome);
            for (trigger, now, expected) in [
                (PanelOpened, 34_999, Skip),
                (PanelOpened, 35_000, Start),
                (Refresh, 20_000, Start),
                (Wake, 20_000, Start),
                (NetworkBack, 20_000, Start),
                (Timer, 20_000, Start),
                (Timer, 80_000, Start),
            ] {
                assert_eq!(
                    schedule.clone().on_trigger(trigger, at(now)),
                    expected,
                    "{trigger:?} at {now}"
                );
            }
        }
    }

    #[test]
    fn opening_the_panel_starts_a_sync_after_the_clock_moves_backward() {
        let mut schedule = finished(Succeeded);
        assert_eq!(schedule.on_trigger(PanelOpened, at(19_999)), Start);
    }

    #[test]
    fn a_reset_at_or_before_now_uses_the_normal_interval() {
        let now = 20_000;
        for reset in [now, now - 1] {
            let mut schedule = SyncSchedule::new();
            assert_eq!(schedule.on_trigger(Timer, at(0)), Start);
            assert_eq!(
                schedule.on_finished(&Failed(RateLimited(at(reset))), at(now)),
                At(at(now + 60_000))
            );
        }
    }

    #[test]
    fn only_panel_opening_waits_for_the_rate_limit_reset() {
        let mut schedule = finished(Failed(RateLimited(at(90_000))));
        for trigger in [Timer, Refresh, Wake, NetworkBack] {
            assert_eq!(schedule.clone().on_trigger(trigger, at(20_000)), Start);
        }
        assert_eq!(schedule.on_trigger(PanelOpened, at(89_999)), Skip);
        assert_eq!(schedule.on_trigger(PanelOpened, at(90_000)), Start);
    }

    #[test]
    fn transient_failures_keep_the_rate_limit_but_success_and_login_failures_clear_it() {
        let limit = RateLimited(at(90_000));
        for (outcome, visible, decision) in [
            (Succeeded, None, Start),
            (Failed(Offline), Some(limit.clone()), Skip),
            (Failed(GitHubFailing), Some(limit.clone()), Skip),
            (Failed(LoginRevoked), Some(LoginRevoked), Start),
        ] {
            let mut schedule = finished(Failed(limit.clone()));
            assert_eq!(schedule.on_trigger(Refresh, at(21_000)), Start);
            schedule.on_finished(&outcome, at(22_000));
            assert_eq!(schedule.visible_failure(), visible.as_ref());
            assert_eq!(schedule.on_trigger(PanelOpened, at(37_000)), decision);
        }
    }

    #[test]
    fn backoff_wins_when_the_reset_is_earlier_and_expired_limits_are_dropped() {
        for (reset, waiting) in [(50_000, Some(at(50_000))), (21_000, None)] {
            let mut schedule = finished(Failed(RateLimited(at(reset))));
            assert_eq!(schedule.on_trigger(Refresh, at(21_000)), Start);
            assert_eq!(
                schedule.on_finished(&Failed(Offline), at(22_000)),
                At(at(82_000))
            );
            assert_eq!(schedule.rate_limit_reset, waiting);
        }
    }

    #[test]
    fn login_failures_leave_the_next_sync_to_a_trigger() {
        for failure in [LoginExpired, LoginRevoked] {
            let mut schedule = SyncSchedule::new();
            assert_eq!(schedule.on_trigger(Timer, at(0)), Start);
            assert_eq!(
                schedule.on_finished(&Failed(failure.clone()), at(1)),
                WhenLoggedIn
            );
            assert_eq!(schedule.visible_failure(), Some(&failure));
            for trigger in TRIGGERS {
                assert_eq!(schedule.clone().on_trigger(trigger, at(15_001)), Start);
            }
        }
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
    fn backoff_stays_capped_when_the_failure_count_saturates() {
        let mut schedule = SyncSchedule {
            transient_failures_since_success: u32::MAX,
            ..SyncSchedule::default()
        };
        assert_eq!(schedule.on_trigger(Timer, at(0)), Start);
        assert_eq!(
            schedule.on_finished(&Failed(Offline), at(0)),
            At(at(900_000))
        );
        assert_eq!(schedule.visible_failure(), Some(&Offline));
        assert_eq!(schedule.on_trigger(Timer, at(i64::MAX)), Start);
        assert_eq!(
            schedule.on_finished(&Succeeded, at(i64::MAX)),
            At(at(i64::MAX))
        );
        assert_eq!(schedule.on_trigger(PanelOpened, at(i64::MAX)), Skip);
    }
}
