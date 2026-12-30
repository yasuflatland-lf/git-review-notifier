use std::sync::atomic::{AtomicU64, Ordering};

/// A counter that work reads when it starts and compares when it is about to apply a result.
#[derive(Default)]
pub struct Generation(AtomicU64);

impl Generation {
    pub fn current(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }

    /// Makes every earlier value stale and returns the new one.
    pub fn advance(&self) -> u64 {
        self.0.fetch_add(1, Ordering::SeqCst).wrapping_add(1)
    }

    pub fn is_current(&self, value: u64) -> bool {
        self.current() == value
    }
}

#[test]
fn advancing_makes_earlier_values_stale() {
    let generation = Generation::default();
    let initial = generation.current();
    let first = generation.advance();
    assert!(generation.is_current(first));
    let second = generation.advance();
    assert!(!generation.is_current(initial));
    assert!(!generation.is_current(first));
    assert!(generation.is_current(second));
}
