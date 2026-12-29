use grn_domain::pull_request::Snapshot;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fetched {
    pub snapshot: Snapshot,
    /// Either search reached its limit of 100 pull requests.
    pub truncated: bool,
}
