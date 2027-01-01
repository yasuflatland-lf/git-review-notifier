#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AppearanceError {
    #[error("appearance level is above 100")]
    LevelOutOfRange,
}

/// A whole number from 0 to 100.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppearanceLevel(u8);

impl AppearanceLevel {
    pub fn new(value: u8) -> Result<Self, AppearanceError> {
        if value > 100 {
            return Err(AppearanceError::LevelOutOfRange);
        }
        Ok(Self(value))
    }

    pub fn value(self) -> u8 {
        self.0
    }
}

/// How light the background and the text are in dark appearance. Both default to 50.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DarkAppearance {
    background: AppearanceLevel,
    text: AppearanceLevel,
}

impl DarkAppearance {
    pub fn new(background: AppearanceLevel, text: AppearanceLevel) -> Self {
        Self { background, text }
    }

    pub fn background(self) -> AppearanceLevel {
        self.background
    }

    pub fn text(self) -> AppearanceLevel {
        self.text
    }
}

impl Default for DarkAppearance {
    fn default() -> Self {
        Self::new(AppearanceLevel(50), AppearanceLevel(50))
    }
}
