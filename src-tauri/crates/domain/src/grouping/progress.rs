use super::{GroupKey, GroupingError, PatternRule, Sequence, apply_patterns};
use crate::{
    attention,
    pull_request::{PullRequestSnapshot, ReviewRequestTarget, Snapshot},
};
use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgressKind {
    /// The viewer's series. Done means no longer open.
    Merged,
    /// Someone else's series. Done means the viewer has reviewed it.
    Reviewed,
}

/// `done` out of `total`. `total` is at least 1 and `done` is at most `total`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeriesProgress {
    kind: ProgressKind,
    done: u32,
    total: u32,
}

impl SeriesProgress {
    pub fn new(kind: ProgressKind, done: u32, total: u32) -> Result<Self, GroupingError> {
        if total == 0 {
            return Err(GroupingError::EmptySeries);
        }
        if done > total {
            return Err(GroupingError::DonePastTotal);
        }
        Ok(Self { kind, done, total })
    }

    pub fn kind(&self) -> ProgressKind {
        self.kind
    }

    pub fn done(&self) -> u32 {
        self.done
    }

    pub fn total(&self) -> u32 {
        self.total
    }
}

/// Progress per group key, kept apart for the viewer's pull requests and for everyone else's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SeriesProgressIndex {
    authored: BTreeMap<GroupKey, SeriesProgress>,
    reviewing: BTreeMap<GroupKey, SeriesProgress>,
}

impl SeriesProgressIndex {
    /// Progress of the viewer's pull requests with this key.
    pub fn authored(&self, key: &GroupKey) -> Option<SeriesProgress> {
        self.authored.get(key).copied()
    }

    /// Progress of other people's pull requests with this key.
    pub fn reviewing(&self, key: &GroupKey) -> Option<SeriesProgress> {
        self.reviewing.get(key).copied()
    }
}

#[derive(Default)]
struct Series<'a> {
    authored: Vec<Option<Sequence>>,
    others: Vec<&'a PullRequestSnapshot>,
}

pub fn series_progress(rules: &[PatternRule], snapshot: &Snapshot) -> SeriesProgressIndex {
    let mut series = BTreeMap::<GroupKey, Series>::new();
    for pr in snapshot.pull_requests().values() {
        let Some(matched) = apply_patterns(rules, pr.title()) else {
            continue;
        };
        let members = series.entry(matched.key).or_default();
        if attention::viewer_is_author(pr, snapshot.viewer()) {
            members.authored.push(matched.sequence);
        } else {
            members.others.push(pr);
        }
    }

    let mut index = SeriesProgressIndex::default();
    for (key, members) in series {
        if members.others.is_empty() {
            if let Some(progress) = authored_progress(&members.authored) {
                index.authored.insert(key, progress);
            }
        } else if let Some(progress) = reviewing_progress(&members.others) {
            index.reviewing.insert(key, progress);
        }
    }
    index
}

fn authored_progress(sequences: &[Option<Sequence>]) -> Option<SeriesProgress> {
    let total = sequences.first()?.as_ref()?.length()?;
    let mut positions = HashSet::new();
    for &sequence in sequences {
        let sequence = sequence?;
        if sequence.length() != Some(total) || !positions.insert(sequence.position()) {
            return None;
        }
    }
    // Distinct positions in 1..=total cannot outnumber the series length.
    let open = u32::try_from(positions.len()).ok()?;
    SeriesProgress::new(ProgressKind::Merged, total - open, total).ok()
}

fn reviewing_progress(others: &[&PullRequestSnapshot]) -> Option<SeriesProgress> {
    let mut total = 0u32;
    let mut reviewed = 0;
    for pr in others {
        if pr.review_requests().contains(&ReviewRequestTarget::Me) {
            total = total.checked_add(1)?;
        } else if pr.viewer_latest_review().is_some() {
            total = total.checked_add(1)?;
            reviewed += 1;
        }
    }
    SeriesProgress::new(ProgressKind::Reviewed, reviewed, total).ok()
}
