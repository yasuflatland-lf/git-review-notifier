use pr_nudger_domain::time::Timestamp;

/// What the loop observed at one check of the clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tick {
    pub now: Timestamp,
    pub online: bool,
}
