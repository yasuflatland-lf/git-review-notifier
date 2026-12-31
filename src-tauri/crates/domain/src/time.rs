/// Milliseconds since the Unix epoch in UTC.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Timestamp {
    millis: i64,
}

impl Timestamp {
    pub fn new(millis: i64) -> Self {
        Self { millis }
    }

    pub fn millis(&self) -> i64 {
        self.millis
    }

    /// The time `length` after this one. Saturates at the limits of `i64`.
    pub fn plus(self, length: Millis) -> Timestamp {
        Self::new(self.millis.saturating_add(length.value()))
    }

    /// The length from `earlier` to this time, negative when `earlier` is later.
    /// Saturates at the limits of `i64`.
    pub fn since(self, earlier: Timestamp) -> Millis {
        Millis::new(self.millis.saturating_sub(earlier.millis))
    }
}

/// A signed length of time in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Millis {
    value: i64,
}

impl Millis {
    pub const fn new(value: i64) -> Self {
        Self { value }
    }

    pub const fn value(self) -> i64 {
        self.value
    }

    /// Saturates at the limits of `i64`.
    pub const fn times(self, factor: i64) -> Self {
        Self::new(self.value.saturating_mul(factor))
    }

    /// The length without its sign. `i64::MIN` becomes `i64::MAX`.
    pub const fn abs(self) -> Self {
        Self::new(self.value.saturating_abs())
    }
}
