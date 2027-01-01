use pr_nudger_domain::{
    fading::{FadeDays, Fading},
    time::Timestamp,
};
use proptest::prelude::*;

proptest! {
    #[test]
    fn fading_new_selects_the_variant_matching_the_flag(days in 1u16..=365) {
        let days = FadeDays::new(days).unwrap();
        prop_assert_eq!(Fading::new(true, days), Fading::On(days));
        prop_assert_eq!(Fading::new(false, days), Fading::Off(days));
    }

    #[test]
    fn fading_on_adds_whole_days(activity in any::<i64>(), days in 1u16..=365) {
        let fading = Fading::On(FadeDays::new(days).unwrap());
        let expected = activity.saturating_add(i64::from(days) * 86_400_000);
        prop_assert_eq!(fading.fades_at(Timestamp::new(activity)), Some(Timestamp::new(expected)));
    }

    #[test]
    fn fading_off_has_no_fade_time(activity in any::<i64>(), days in 1u16..=365) {
        let fading = Fading::Off(FadeDays::new(days).unwrap());
        prop_assert_eq!(fading.fades_at(Timestamp::new(activity)), None);
    }

    #[test]
    fn fade_time_saturates_near_the_limit(days in 1u16..=365, remaining in 0i64..86_400_000) {
        let fading = Fading::On(FadeDays::new(days).unwrap());
        let activity = Timestamp::new(i64::MAX - remaining);
        prop_assert_eq!(fading.fades_at(activity), Some(Timestamp::new(i64::MAX)));
    }
}
