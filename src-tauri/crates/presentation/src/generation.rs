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
