use grn_application::ports::Clock;
use grn_domain::time::Timestamp;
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
    use std::time::Duration;

    #[test]
    fn epoch_is_zero() {
        assert_eq!(timestamp(UNIX_EPOCH).millis(), 0);
    }

    #[test]
    fn converts_utc_seconds_to_milliseconds() {
        let start_of_2000 = UNIX_EPOCH + Duration::from_secs(946_684_800);
        assert_eq!(timestamp(start_of_2000).millis(), 946_684_800_000);
    }

    #[test]
    fn truncates_sub_millisecond_precision() {
        assert_eq!(
            timestamp(UNIX_EPOCH + Duration::from_micros(1_999)).millis(),
            1
        );
    }

    #[test]
    fn times_before_the_epoch_are_negative() {
        assert_eq!(
            timestamp(UNIX_EPOCH - Duration::from_millis(42)).millis(),
            -42
        );
    }

    #[test]
    fn now_falls_between_system_readings() {
        let before = timestamp(SystemTime::now());
        let now = SystemClock.now();
        let after = timestamp(SystemTime::now());
        assert!((before..=after).contains(&now));
    }
}
