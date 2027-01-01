use crate::time::{Millis, Timestamp};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FadingError {
    #[error("fade days are outside 1 to 365")]
    DaysOutOfRange,
}

/// A whole number of days from 1 to 365.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FadeDays(u16);

impl FadeDays {
    pub const MIN: FadeDays = Self(1);
    pub const MAX: FadeDays = Self(365);

    pub fn new(value: u16) -> Result<Self, FadingError> {
        if !(Self::MIN.0..=Self::MAX.0).contains(&value) {
            return Err(FadingError::DaysOutOfRange);
        }
        Ok(Self(value))
    }

    pub fn value(self) -> u16 {
        self.0
    }
}

/// Whether old rows fade, and after how many days. Off keeps the number for the next time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fading {
    On(FadeDays),
    Off(FadeDays),
}

impl Fading {
    pub fn new(on: bool, days: FadeDays) -> Self {
        if on { Self::On(days) } else { Self::Off(days) }
    }

    pub fn is_on(self) -> bool {
        matches!(self, Self::On(_))
    }

    pub fn days(self) -> FadeDays {
        match self {
            Self::On(days) | Self::Off(days) => days,
        }
    }

    /// The time a row with this activity time starts to fade. Nothing when fading is off.
    pub fn fades_at(self, activity: Timestamp) -> Option<Timestamp> {
        const DAY: Millis = Millis::new(86_400_000);
        match self {
            Self::On(days) => Some(activity.plus(DAY.times(i64::from(days.value())))),
            Self::Off(_) => None,
        }
    }
}

impl Default for Fading {
    fn default() -> Self {
        Self::On(FadeDays(30))
    }
}
