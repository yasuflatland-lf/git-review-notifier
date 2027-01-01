use pr_nudger_application::ports::Clock;
use pr_nudger_domain::time::Timestamp;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Timestamp {
        timestamp(SystemTime::now())
    }
}

fn timestamp(time: SystemTime) -> Timestamp {
    let millis = match time.duration_since(UNIX_EPOCH) {
        Ok(elapsed) => i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX),
        Err(error) => i64::try_from(error.duration().as_millis()).map_or(i64::MIN, |ms| -ms),
    };
    Timestamp::new(millis)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use std::time::Duration;

    proptest! {
        #![proptest_config(crate::proptest_config::config(256))]

        #[test]
        fn timestamp_is_whole_milliseconds_from_the_epoch(
            seconds in 0u64..10_000 * 365 * 24 * 60 * 60,
            nanos in 0u32..1_000_000_000,
        ) {
            let d = Duration::new(seconds, nanos);
            let millis = d.as_millis() as i64;
            prop_assert_eq!(timestamp(UNIX_EPOCH + d).millis(), millis);
            // On Windows, SystemTime cannot represent dates before 1601.
            if let Some(before) = UNIX_EPOCH.checked_sub(d) {
                prop_assert_eq!(timestamp(before).millis(), -millis);
            }
        }
    }

    #[test]
    fn now_falls_between_system_readings() {
        let before = timestamp(SystemTime::now());
        let now = SystemClock.now();
        let after = timestamp(SystemTime::now());
        assert!((before..=after).contains(&now));
    }
}
