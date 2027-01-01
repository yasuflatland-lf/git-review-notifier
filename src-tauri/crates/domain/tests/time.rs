use crate::strategies;
use pr_nudger_domain::time::{Millis, Timestamp};
use proptest::prelude::*;

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn plus_then_since_returns_the_length(
        start in -1_000_000_000_000i64..=1_000_000_000_000,
        length in -1_000_000_000_000i64..=1_000_000_000_000,
    ) {
        let start = Timestamp::new(start);
        let length = Millis::new(length);
        prop_assert_eq!(start.plus(length).since(start), length);
    }
}

#[test]
fn time_arithmetic_saturates() {
    let latest = Timestamp::new(i64::MAX);
    assert_eq!(latest.plus(Millis::new(1)), latest);

    let distance = Timestamp::new(i64::MIN).since(latest);
    assert_eq!(distance, Millis::new(i64::MIN));
    assert_eq!(distance.abs(), Millis::new(i64::MAX));
    assert_eq!(Millis::new(i64::MAX).times(2), Millis::new(i64::MAX));
}
