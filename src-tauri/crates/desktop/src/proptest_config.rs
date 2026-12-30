use proptest::prelude::ProptestConfig;

/// The configuration every property test in this crate uses. Failure persistence is off.
pub(crate) fn config(cases: u32) -> ProptestConfig {
    ProptestConfig {
        cases,
        failure_persistence: None,
        ..ProptestConfig::default()
    }
}
