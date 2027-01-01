use pr_nudger_domain::{departure::Departure, pull_request::Snapshot};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fetched {
    pub snapshot: Snapshot,
    /// Pull requests that left the snapshot, newest first.
    pub departed: Vec<Departure>,
    /// At least one of the three searches reached its limit of 100 pull requests.
    pub truncated: bool,
}
