use pr_nudger_domain::time::Timestamp;
use thiserror::Error;

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum SourceError {
    #[error("network offline")]
    Offline,
    #[error("unauthorized request")]
    Unauthorized,
    #[error("rate limited until {reset:?}")]
    RateLimited { reset: Timestamp },
    #[error("pull request source unavailable")]
    Unavailable,
}

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum UpdateCheckError {
    #[error("network offline")]
    Offline,
    #[error("latest version source unavailable")]
    Unavailable,
    #[error("invalid latest version response")]
    Invalid,
}

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum StoreError {
    /// The diagnostic must never contain tokens.
    #[error("store operation failed: {0}")]
    Failed(String),
}

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum SystemError {
    /// The diagnostic must never contain tokens.
    #[error("system operation failed: {0}")]
    Failed(String),
}

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum ShortcutError {
    #[error("shortcut already registered")]
    Clash,
    #[error("unsupported shortcut")]
    Unsupported,
}
