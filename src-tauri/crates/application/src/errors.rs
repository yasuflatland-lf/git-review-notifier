use grn_domain::time::Timestamp;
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
pub enum AuthError {
    #[error("device login not configured")]
    NotConfigured,
    #[error("login expired")]
    Expired,
    #[error("access denied")]
    Denied,
    #[error("login revoked")]
    Revoked,
    #[error("network offline")]
    Offline,
    #[error("authentication unavailable")]
    Unavailable,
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
