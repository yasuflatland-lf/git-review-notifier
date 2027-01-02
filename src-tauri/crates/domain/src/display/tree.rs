use super::{ReferenceText, RowSummary, summary::summarize};
use crate::{
    attention::Muted,
    fading::Fading,
    grouping::{GroupKey, Sequence, SeriesProgress},
    identity::{Actor, PullRequestRef, RepositoryName},
    marked_text::MarkedText,
    merge_readiness::MergeReadiness,
    open_target::OpenTarget,
    pull_request::{Excerpt, ReviewRequestTarget},
    section::SectionKey,
    time::Timestamp,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DisplayError {
    #[error("group requires at least two pull requests")]
    GroupTooSmall,
    #[error("duplicate pull request reference")]
    DuplicatePullRequest,
    #[error("actor line requires an actor")]
    EmptyActorLine,
    #[error("a reply requires at least one unanswered comment")]
    NoUnansweredComments,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Collapsed {
    Yes,
    No,
}

impl From<bool> for Collapsed {
    fn from(value: bool) -> Self {
        if value { Self::Yes } else { Self::No }
    }
}

impl Collapsed {
    pub fn is_yes(self) -> bool {
        self == Self::Yes
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewActivity {
    Yes,
    No,
}

impl From<bool> for NewActivity {
    fn from(value: bool) -> Self {
        if value { Self::Yes } else { Self::No }
    }
}

impl NewActivity {
    pub fn is_yes(self) -> bool {
        self == Self::Yes
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewerAuthored {
    Yes,
    No,
}

impl From<bool> for ViewerAuthored {
    fn from(value: bool) -> Self {
        if value { Self::Yes } else { Self::No }
    }
}

impl ViewerAuthored {
    pub fn is_yes(self) -> bool {
        self == Self::Yes
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayTree {
    to_do: Vec<Section>,
    watching: Vec<Section>,
    match_count: Option<u32>,
}

// Compare the titles left after grouping and search, separately for each tab.
fn mark_duplicate_titles(sections: &mut [Section]) {
    use std::collections::btree_map;
    let mut seen = BTreeMap::new();
    for section in sections {
        let scope = match &section.key {
            SectionKey::Repository(repo) => Some(repo),
            SectionKey::Category(_) => None,
        };
        for entry in &mut section.entries {
            let rows = match entry {
                Entry::Row(row) => std::slice::from_mut(row.as_mut()),
                Entry::Group(group) => group.rows.as_mut_slice(),
            };
            for row in rows {
                match seen.entry((scope, row.title.text())) {
                    btree_map::Entry::Vacant(slot) => {
                        row.show_reference = ReferenceVisibility::DetailsOnly;
                        slot.insert(&mut row.show_reference);
                    }
                    btree_map::Entry::Occupied(slot) => {
                        **slot.into_mut() = ReferenceVisibility::Always;
                        row.show_reference = ReferenceVisibility::Always;
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReferenceVisibility {
    DetailsOnly,
    Always,
}

impl DisplayTree {
    pub fn new(
        mut to_do: Vec<Section>,
        mut watching: Vec<Section>,
        match_count: Option<u32>,
    ) -> Self {
        mark_duplicate_titles(&mut to_do);
        mark_duplicate_titles(&mut watching);
        Self {
            to_do,
            watching,
            match_count,
        }
    }

    pub fn to_do(&self) -> &[Section] {
        &self.to_do
    }
    pub fn watching(&self) -> &[Section] {
        &self.watching
    }
    pub fn watching_has_new_activity(&self) -> bool {
        self.watching
            .iter()
            .flat_map(Section::entries)
            .any(|entry| match entry {
                Entry::Row(row) => row.new_activity(),
                Entry::Group(group) => group.rows().iter().any(Row::new_activity),
            })
    }

    pub fn match_count(&self) -> Option<u32> {
        self.match_count
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    key: SectionKey,
    count: u32,
    muted: Muted,
    collapsed: Collapsed,
    entries: Vec<Entry>,
}

impl Section {
    pub fn new(
        key: SectionKey,
        count: u32,
        muted: Muted,
        collapsed: Collapsed,
        entries: Vec<Entry>,
    ) -> Self {
        Self {
            key,
            count,
            muted,
            collapsed,
            entries,
        }
    }

    pub fn key(&self) -> &SectionKey {
        &self.key
    }

    pub fn count(&self) -> u32 {
        self.count
    }

    pub fn muted(&self) -> bool {
        self.muted.is_yes()
    }

    pub fn collapsed(&self) -> bool {
        self.collapsed.is_yes()
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    key: GroupKey,
    shared_repository: Option<RepositoryName>,
    rows: Vec<Row>,
    collapsed: Collapsed,
    progress: Option<SeriesProgress>,
}

fn check_unique_pull_requests(rows: &[Row]) -> Result<(), DisplayError> {
    let references: BTreeSet<_> = rows.iter().map(Row::pull_request).collect();
    if references.len() != rows.len() {
        return Err(DisplayError::DuplicatePullRequest);
    }
    Ok(())
}

impl Group {
    pub fn new(
        key: GroupKey,
        shared_repository: Option<RepositoryName>,
        rows: Vec<Row>,
        collapsed: Collapsed,
        progress: Option<SeriesProgress>,
    ) -> Result<Self, DisplayError> {
        if rows.len() < 2 {
            return Err(DisplayError::GroupTooSmall);
        }
        check_unique_pull_requests(&rows)?;
        Ok(Self {
            key,
            shared_repository,
            rows,
            collapsed,
            progress,
        })
    }

    pub(crate) fn filtered(
        key: GroupKey,
        shared_repository: Option<RepositoryName>,
        rows: Vec<Row>,
        progress: Option<SeriesProgress>,
    ) -> Result<Self, DisplayError> {
        if rows.is_empty() {
            return Err(DisplayError::GroupTooSmall);
        }
        check_unique_pull_requests(&rows)?;
        Ok(Self {
            key,
            shared_repository,
            rows,
            collapsed: Collapsed::No,
            progress,
        })
    }

    pub fn key(&self) -> &GroupKey {
        &self.key
    }

    pub fn progress(&self) -> Option<SeriesProgress> {
        self.progress
    }

    pub fn shared_repository(&self) -> Option<&RepositoryName> {
        self.shared_repository.as_ref()
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub fn collapsed(&self) -> bool {
        self.collapsed.is_yes()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Row(Box<Row>),
    Group(Group),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pull_request: PullRequestRef,
    title: MarkedText,
    reference: ReferenceText,
    new_activity: NewActivity,
    muted: Muted,
    target: OpenTarget,
    viewer_authored: ViewerAuthored,
    sequence: Option<Sequence>,
    actor_lines: Vec<ActorLine>,
    status_line: Option<StatusLine>,
    summary: Option<RowSummary>,
    fades_at: Option<Timestamp>,
    show_reference: ReferenceVisibility,
}

impl Row {
    pub fn new(
        pull_request: PullRequestRef,
        title: MarkedText,
        reference: ReferenceText,
        new_activity: NewActivity,
        muted: Muted,
        target: OpenTarget,
    ) -> Self {
        Self {
            pull_request,
            title,
            reference,
            new_activity,
            muted,
            target,
            viewer_authored: ViewerAuthored::No,
            sequence: Default::default(),
            actor_lines: Default::default(),
            status_line: Default::default(),
            summary: None,
            fades_at: None,
            show_reference: ReferenceVisibility::DetailsOnly,
        }
    }

    pub fn with_viewer_authored(self, viewer_authored: ViewerAuthored) -> Self {
        Self {
            viewer_authored,
            ..self
        }
    }

    pub fn viewer_authored(&self) -> bool {
        self.viewer_authored.is_yes()
    }

    pub fn activity_time(&self) -> Option<Timestamp> {
        self.actor_lines.iter().map(ActorLine::time).max()
    }

    pub fn with_sequence(self, sequence: Option<Sequence>) -> Self {
        Self { sequence, ..self }
    }

    pub fn with_lines(
        self,
        actor_lines: Vec<ActorLine>,
        status_line: Option<StatusLine>,
        updated_at: Timestamp,
    ) -> Self {
        Self {
            summary: summarize(&actor_lines, status_line.as_ref(), updated_at),
            actor_lines,
            status_line,
            ..self
        }
    }

    /// Sets the time the row starts to fade. Leaves it empty when the row has no summary or has new activity.
    pub fn with_fading(self, fading: Fading) -> Self {
        let fades_at = if self.new_activity() {
            None
        } else {
            self.summary()
                .and_then(|summary| fading.fades_at(summary.time()))
        };
        Self { fades_at, ..self }
    }

    pub fn fades_at(&self) -> Option<Timestamp> {
        self.fades_at
    }

    pub fn summary(&self) -> Option<&RowSummary> {
        self.summary.as_ref()
    }

    pub fn show_reference(&self) -> bool {
        self.show_reference == ReferenceVisibility::Always
    }

    pub fn details_matched(&self) -> bool {
        let Some(summary) = self.summary() else {
            return false;
        };
        if !self.title.ranges().is_empty()
            || (self.show_reference() && self.reference.is_marked())
            || summary
                .lead()
                .is_some_and(|(_, name)| !name.ranges().is_empty())
        {
            return false;
        }
        self.reference.is_marked()
            || self
                .actor_lines
                .iter()
                .flat_map(ActorLine::actors)
                .any(|(_, name)| !name.ranges().is_empty())
    }

    pub fn pull_request(&self) -> &PullRequestRef {
        &self.pull_request
    }

    pub fn title(&self) -> &MarkedText {
        &self.title
    }

    pub fn reference(&self) -> &ReferenceText {
        &self.reference
    }

    pub fn new_activity(&self) -> bool {
        self.new_activity.is_yes()
    }

    pub fn muted(&self) -> bool {
        self.muted.is_yes()
    }

    pub fn target(&self) -> &OpenTarget {
        &self.target
    }

    pub fn sequence(&self) -> Option<Sequence> {
        self.sequence
    }

    pub fn actor_lines(&self) -> &[ActorLine] {
        &self.actor_lines
    }

    pub fn status_line(&self) -> Option<&StatusLine> {
        self.status_line.as_ref()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActorLine {
    activity: ActorActivity,
    time: Timestamp,
    target: OpenTarget,
}

/// What one actor line says. Read it from `ActorLine::activity`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActorActivity {
    ReviewRequested {
        by: (Actor, MarkedText),
        from: ReviewRequestTarget,
    },
    Replied {
        by: (Actor, MarkedText),
        unanswered_comments: u32,
        excerpt: Option<Excerpt>,
    },
    ChangesRequested {
        by: (Actor, MarkedText),
    },
    Approved {
        by: Vec<(Actor, MarkedText)>,
    },
}

impl ActorLine {
    fn plain_name(actor: Actor) -> (Actor, MarkedText) {
        let name = MarkedText::plain(actor.login().as_str().into());
        (actor, name)
    }

    pub fn review_requested(
        by: Actor,
        from: ReviewRequestTarget,
        time: Timestamp,
        target: OpenTarget,
    ) -> Self {
        Self {
            activity: ActorActivity::ReviewRequested {
                by: Self::plain_name(by),
                from,
            },
            time,
            target,
        }
    }

    pub fn replied(
        by: Actor,
        unanswered_comments: u32,
        excerpt: Option<Excerpt>,
        time: Timestamp,
        target: OpenTarget,
    ) -> Result<Self, DisplayError> {
        if unanswered_comments == 0 {
            return Err(DisplayError::NoUnansweredComments);
        }
        Ok(Self {
            activity: ActorActivity::Replied {
                by: Self::plain_name(by),
                unanswered_comments,
                excerpt: excerpt.filter(|text| !text.is_empty()),
            },
            time,
            target,
        })
    }

    pub fn changes_requested(by: Actor, time: Timestamp, target: OpenTarget) -> Self {
        Self {
            activity: ActorActivity::ChangesRequested {
                by: Self::plain_name(by),
            },
            time,
            target,
        }
    }

    pub fn approved(
        approvers: Vec<Actor>,
        time: Timestamp,
        target: OpenTarget,
    ) -> Result<Self, DisplayError> {
        if approvers.is_empty() {
            return Err(DisplayError::EmptyActorLine);
        }
        Ok(Self {
            activity: ActorActivity::Approved {
                by: approvers.into_iter().map(Self::plain_name).collect(),
            },
            time,
            target,
        })
    }

    pub fn activity(&self) -> &ActorActivity {
        &self.activity
    }

    /// Every actor on the line, in order. One entry unless the line is an approval.
    pub fn actors(&self) -> &[(Actor, MarkedText)] {
        match &self.activity {
            ActorActivity::ReviewRequested { by, .. }
            | ActorActivity::Replied { by, .. }
            | ActorActivity::ChangesRequested { by } => std::slice::from_ref(by),
            ActorActivity::Approved { by } => by,
        }
    }

    /// Replaces each actor's name, in order. `names` has one entry per actor.
    pub(crate) fn with_names(self, names: Vec<MarkedText>) -> Self {
        let mut line = self;
        let actors = match &mut line.activity {
            ActorActivity::ReviewRequested { by, .. }
            | ActorActivity::Replied { by, .. }
            | ActorActivity::ChangesRequested { by } => std::slice::from_mut(by),
            ActorActivity::Approved { by } => by.as_mut_slice(),
        };
        for ((_, name), replacement) in actors.iter_mut().zip(names) {
            *name = replacement;
        }
        line
    }

    pub fn time(&self) -> Timestamp {
        self.time
    }

    pub fn target(&self) -> &OpenTarget {
        &self.target
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusLine {
    readiness: MergeReadiness,
    target: OpenTarget,
}

impl StatusLine {
    pub fn new(readiness: MergeReadiness, target: OpenTarget) -> Self {
        Self { readiness, target }
    }

    pub fn readiness(&self) -> &MergeReadiness {
        &self.readiness
    }

    pub fn target(&self) -> &OpenTarget {
        &self.target
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewRows {
    pub key: GroupKey,
    /// Set when every member is in the same repository.
    pub shared_repository: Option<RepositoryName>,
    pub rows: Vec<Row>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::Host;

    #[test]
    fn filtered_group_rejects_duplicate_pull_requests() {
        let host = Host::new("github.com").unwrap();
        let repository = RepositoryName::new("acme".into(), "api".into()).unwrap();
        let target = OpenTarget::new("https://github.com/acme/api/pull/1", &host).unwrap();
        let row = Row::new(
            PullRequestRef::new(host, repository, 1).unwrap(),
            MarkedText::new("Title".into(), vec![]).unwrap(),
            ReferenceText::new(None, MarkedText::plain("#1".into())),
            NewActivity::No,
            Muted::No,
            target,
        );
        let key = GroupKey::new("A1".into()).unwrap();
        assert_eq!(
            Group::filtered(key, None, vec![row.clone(), row], None),
            Err(DisplayError::DuplicatePullRequest)
        );
    }
}
