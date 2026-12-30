#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HttpFailure {
    /// The connection could not be made.
    Offline,
    /// Anything else: a timeout, a dropped connection, a cut body, a refused redirect.
    Unavailable,
}

/// `Offline` when `error.is_connect() && !error.is_timeout()`, otherwise `Unavailable`.
pub(crate) fn classify(error: &reqwest::Error) -> HttpFailure {
    if error.is_connect() && !error.is_timeout() {
        HttpFailure::Offline
    } else {
        HttpFailure::Unavailable
    }
}
