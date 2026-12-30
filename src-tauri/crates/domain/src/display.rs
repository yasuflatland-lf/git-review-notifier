use crate::{
    attention::{self, Attention, AttentionCategory, Muted, MutedRepositories},
    error::ValueError,
    grouping::{
        GroupKey, PatternRule, PreviewGroup, Sequence, TitleMatch, apply_patterns, sequence_order,
    },
    identity::{Actor, KnownBots, PullRequestRef, RepositoryName, Viewer},
    marked_text::MarkedText,
    merge_readiness::MergeReadiness,
    open_target::OpenTarget,
    pull_request::{PullRequestSnapshot, ReviewRequestTarget},
    search::{SearchQuery, SearchableFields, match_fields},
    section::SectionKey,
    settings::{CollapseKey, CollapseState, View},
    time::Timestamp,
    tracking::TrackedPullRequests,
};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
};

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
    sections: Vec<Section>,
    match_count: Option<u32>,
}

impl DisplayTree {
    pub fn new(sections: Vec<Section>, match_count: Option<u32>) -> Self {
        Self {
            sections,
            match_count,
        }
    }

    pub fn sections(&self) -> &[Section] {
        &self.sections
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
}

fn check_unique_pull_requests(rows: &[Row]) -> Result<(), ValueError> {
    let references: BTreeSet<_> = rows.iter().map(Row::pull_request).collect();
    if references.len() != rows.len() {
        return Err(ValueError::DuplicatePullRequest);
    }
    Ok(())
}

impl Group {
    pub fn new(
        key: GroupKey,
        shared_repository: Option<RepositoryName>,
        rows: Vec<Row>,
        collapsed: Collapsed,
    ) -> Result<Self, ValueError> {
        if rows.len() < 2 {
            return Err(ValueError::GroupTooSmall);
        }
        check_unique_pull_requests(&rows)?;
        Ok(Self {
            key,
            shared_repository,
            rows,
            collapsed,
        })
    }

    pub(crate) fn filtered(
        key: GroupKey,
        shared_repository: Option<RepositoryName>,
        rows: Vec<Row>,
    ) -> Result<Self, ValueError> {
        if rows.is_empty() {
            return Err(ValueError::GroupTooSmall);
        }
        check_unique_pull_requests(&rows)?;
        Ok(Self {
            key,
            shared_repository,
            rows,
            collapsed: Collapsed::No,
        })
    }

    pub fn key(&self) -> &GroupKey {
        &self.key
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Emphasis {
    Normal,
    Quiet,
    Dimmed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pull_request: PullRequestRef,
    title: MarkedText,
    reference: MarkedText,
    emphasis: Emphasis,
    new_activity: NewActivity,
    muted: Muted,
    target: OpenTarget,
    viewer_authored: ViewerAuthored,
    sequence: Option<Sequence>,
    actor_lines: Vec<ActorLine>,
    status_line: Option<StatusLine>,
}

impl Row {
    pub fn new(
        pull_request: PullRequestRef,
        title: MarkedText,
        reference: MarkedText,
        emphasis: Emphasis,
        new_activity: NewActivity,
        muted: Muted,
        target: OpenTarget,
    ) -> Self {
        Self {
            pull_request,
            title,
            reference,
            emphasis,
            new_activity,
            muted,
            target,
            viewer_authored: ViewerAuthored::No,
            sequence: Default::default(),
            actor_lines: Default::default(),
            status_line: Default::default(),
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

    pub fn with_actor_lines(self, actor_lines: Vec<ActorLine>) -> Self {
        Self {
            actor_lines,
            ..self
        }
    }

    pub fn with_status_line(self, status_line: Option<StatusLine>) -> Self {
        Self {
            status_line,
            ..self
        }
    }

    pub fn pull_request(&self) -> &PullRequestRef {
        &self.pull_request
    }

    pub fn title(&self) -> &MarkedText {
        &self.title
    }

    pub fn reference(&self) -> &MarkedText {
        &self.reference
    }

    pub fn emphasis(&self) -> Emphasis {
        self.emphasis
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
        excerpt: Option<String>,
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
        excerpt: Option<String>,
        time: Timestamp,
        target: OpenTarget,
    ) -> Result<Self, ValueError> {
        if unanswered_comments == 0 {
            return Err(ValueError::NoUnansweredComments);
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
    ) -> Result<Self, ValueError> {
        if approvers.is_empty() {
            return Err(ValueError::EmptyActorLine);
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

#[derive(Clone)]
pub struct DisplayItem<'a> {
    pub pull_request: &'a PullRequestSnapshot,
    pub attention: Attention,
    pub readiness: &'a MergeReadiness,
    pub has_new_activity: bool,
}

pub struct DisplayInput<'a> {
    pub items: &'a BTreeMap<&'a PullRequestRef, DisplayItem<'a>>,
    pub viewer: &'a Viewer,
    pub bots: &'a KnownBots,
    pub patterns: &'a [PatternRule],
    pub muted: &'a MutedRepositories,
    pub collapse: &'a CollapseState,
    pub view: View,
    pub query: &'a SearchQuery,
}

pub fn build(input: &DisplayInput<'_>) -> DisplayTree {
    let mut sections = BTreeMap::new();
    for item in input.items.values() {
        let key = match input.view {
            View::ForYou => SectionKey::Category(item.attention.category()),
            View::ByRepository => {
                SectionKey::Repository(item.pull_request.reference().repository().clone())
            }
        };
        sections.entry(key).or_insert_with(Vec::new).push(item);
    }

    // SectionKey orders categories. The stable sort preserves byte order for
    // repository names that tie after lowercasing.
    let mut shown: Vec<_> = sections
        .into_iter()
        .filter_map(|(key, items)| build_section(input, key, items))
        .collect();
    if input.view == View::ByRepository {
        shown.sort_by_cached_key(|(counted, newest, section)| {
            let SectionKey::Repository(repo) = section.key() else {
                unreachable!("repository view has only repository sections")
            };
            (Reverse((*counted, *newest)), repo.alphabetical_key())
        });
    }
    let sections: Vec<_> = shown.into_iter().map(|(_, _, section)| section).collect();
    let matches = (!input.query.is_empty()).then(|| sections.iter().map(Section::count).sum());
    DisplayTree::new(sections, matches)
}

struct GroupHeading {
    key: GroupKey,
    shared_repository: Option<RepositoryName>,
}

struct Batch<'a> {
    heading: Option<GroupHeading>,
    members: Vec<(&'a DisplayItem<'a>, Option<TitleMatch>)>,
}

struct VisibleRow<'a> {
    item: &'a DisplayItem<'a>,
    time: Timestamp,
    row: Row,
}

fn form_batches<'a>(input: &DisplayInput<'_>, items: Vec<&'a DisplayItem<'a>>) -> Vec<Batch<'a>> {
    let mut groups = BTreeMap::new();
    let mut singles = Vec::new();
    for item in items {
        if let Some(found) = apply_patterns(input.patterns, item.pull_request.title()) {
            groups
                .entry(found.key.clone())
                .or_insert_with(Vec::new)
                .push((item, Some(found)));
        } else {
            singles.push(Batch {
                heading: None,
                members: vec![(item, None)],
            });
        }
    }

    // Membership is fixed before search. Only visible members affect order.
    groups
        .into_iter()
        .map(|(key, members)| Batch {
            heading: (members.len() >= 2).then(|| GroupHeading {
                key,
                shared_repository: if input.view == View::ForYou {
                    shared_repository(
                        members
                            .iter()
                            .map(|(item, _)| item.pull_request.reference()),
                    )
                } else {
                    None
                },
            }),
            members,
        })
        .chain(singles)
        .collect()
}

fn build_section(
    input: &DisplayInput<'_>,
    key: SectionKey,
    items: Vec<&DisplayItem<'_>>,
) -> Option<(u32, Timestamp, Section)> {
    let searching = !input.query.is_empty();
    let mut batches = Vec::new();
    for batch in form_batches(input, items) {
        let grouped = batch.heading.is_some();
        let rows: Vec<_> = batch
            .members
            .into_iter()
            .filter_map(|(item, found)| {
                let row = build_row(input, item, found, grouped)?;
                let time = row
                    .activity_time()
                    .unwrap_or(item.pull_request.updated_at());
                Some(VisibleRow { item, time, row })
            })
            .collect();
        if !rows.is_empty() {
            batches.push((batch.heading, rows));
        }
    }

    let visible_rows = || batches.iter().flat_map(|(_, rows)| rows);
    let newest = visible_rows().map(|row| row.time).max()?;
    let counted = visible_rows()
        .filter(|row| row.item.attention.counted())
        .count() as u32;
    let total = visible_rows().count() as u32;
    let muted = input.view == View::ByRepository
        && visible_rows().any(|visible| input.muted.contains(visible.row.pull_request()));

    let mut entries: Vec<_> = batches
        .into_iter()
        .map(|(heading, rows)| build_entry(input, &key, heading, rows))
        .collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    let count = if searching || input.view == View::ForYou {
        total
    } else {
        counted
    };
    let collapsed = is_collapsed(input, &CollapseKey::Section(key.clone()));
    let section = Section::new(
        key,
        count,
        Muted::from(muted),
        collapsed,
        entries.into_iter().map(|(_, entry)| entry).collect(),
    );
    Some((counted, newest, section))
}

type EntryOrder = (bool, Reverse<Timestamp>, PullRequestRef);

fn build_entry(
    input: &DisplayInput<'_>,
    section: &SectionKey,
    heading: Option<GroupHeading>,
    mut rows: Vec<VisibleRow<'_>>,
) -> (EntryOrder, Entry) {
    let team_only = rows
        .iter()
        .all(|visible| visible.item.attention.category() == AttentionCategory::TeamRequest);
    let (time, reference) = rows
        .iter()
        .map(|visible| (Reverse(visible.time), visible.row.pull_request()))
        .min()
        .expect("a visible batch has rows");
    let order = (team_only, time, reference.clone());

    let Some(heading) = heading else {
        return (order, Entry::Row(Box::new(rows.remove(0).row)));
    };

    rows.sort_by(|a, b| {
        sequence_order(a.row.sequence(), b.row.sequence())
            .then_with(|| b.time.cmp(&a.time))
            .then_with(|| a.row.pull_request().cmp(b.row.pull_request()))
    });
    let members = rows.into_iter().map(|visible| visible.row).collect();
    let group = if input.query.is_empty() {
        let key = CollapseKey::Group(section.clone(), heading.key.clone());
        Group::new(
            heading.key,
            heading.shared_repository,
            members,
            is_collapsed(input, &key),
        )
    } else {
        Group::filtered(heading.key, heading.shared_repository, members)
    };
    (
        order,
        Entry::Group(group.expect("a visible group has members")),
    )
}

fn is_collapsed(input: &DisplayInput<'_>, key: &CollapseKey) -> Collapsed {
    Collapsed::from(input.query.is_empty() && input.collapse.keys().contains(key))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewRows {
    pub key: GroupKey,
    /// Set when every member is in the same repository.
    pub shared_repository: Option<RepositoryName>,
    pub rows: Vec<Row>,
}

/// Keeps members in group order, skipping those absent from the tracked snapshot
/// or whose matched range does not fit the snapshot title.
/// With no snapshot the rows are empty.
pub fn preview_rows(
    group: &PreviewGroup,
    tracked: &TrackedPullRequests,
    muted: &MutedRepositories,
) -> PreviewRows {
    let rows = group
        .members
        .iter()
        .filter_map(|member| {
            let snapshot = tracked.snapshot()?;
            let reference = &member.pull_request;
            let request = snapshot.pull_requests().get(reference)?;
            let title =
                MarkedText::new(request.title().into(), vec![member.matched.clone()]).ok()?;
            Some(
                Row::new(
                    reference.clone(),
                    title,
                    reference_text(
                        true,
                        MarkedText::plain(reference.repository().full_name()),
                        MarkedText::plain(format!("#{}", reference.number())),
                    ),
                    Emphasis::Normal,
                    NewActivity::from(tracked.has_new_activity(reference)),
                    Muted::from(muted.contains(reference)),
                    request.target().clone(),
                )
                .with_viewer_authored(ViewerAuthored::from(attention::viewer_is_author(
                    request,
                    snapshot.viewer(),
                )))
                .with_sequence(member.sequence),
            )
        })
        .collect();
    PreviewRows {
        key: group.key.clone(),
        shared_repository: shared_repository(
            group.members.iter().map(|member| &member.pull_request),
        ),
        rows,
    }
}

/// The repository all references share, or nothing.
fn shared_repository<'a>(
    mut references: impl Iterator<Item = &'a PullRequestRef>,
) -> Option<RepositoryName> {
    let repository = references.next()?.repository();
    references
        .all(|reference| reference.repository() == repository)
        .then(|| repository.clone())
}

/// `repository`, a space, then `number` when `with_repository`. `number` alone otherwise.
fn reference_text(with_repository: bool, repository: MarkedText, number: MarkedText) -> MarkedText {
    if with_repository {
        repository.joined(" ", number)
    } else {
        number
    }
}

fn build_row(
    input: &DisplayInput<'_>,
    item: &DisplayItem<'_>,
    found: Option<TitleMatch>,
    grouped: bool,
) -> Option<Row> {
    let pr = item.pull_request;
    let reference = pr.reference();
    let repo = reference.repository();
    let repository = repo.full_name();
    let number = format!("#{}", reference.number());
    let category = item.attention.category();
    let lines = actor_lines(input, pr, category);
    let names: Vec<_> = lines
        .iter()
        .flat_map(ActorLine::actors)
        .map(|(_, name)| name.text())
        .collect();
    let matches = match_fields(
        &SearchableFields {
            title: pr.title(),
            repository: &repository,
            number: &number,
            actor_names: &names,
        },
        input.query,
    )?;
    let mut names = matches.actor_names.into_iter();
    let lines = lines
        .into_iter()
        .map(|line| {
            let names = names.by_ref().take(line.actors().len()).collect();
            line.with_names(names)
        })
        .collect();

    let for_you = input.view == View::ForYou;
    let reference_text = reference_text(for_you, matches.repository, matches.number);
    let title = if grouped && let Some(found) = &found {
        matches.title.without_pattern(found.matched.clone())
    } else {
        matches.title
    };
    let emphasis = match category {
        AttentionCategory::TeamRequest => Emphasis::Dimmed,
        _ if !item.attention.counted() => Emphasis::Quiet,
        _ => Emphasis::Normal,
    };
    Some(
        Row::new(
            reference.clone(),
            title,
            reference_text,
            emphasis,
            NewActivity::from(item.has_new_activity),
            Muted::from(for_you && input.muted.contains(reference)),
            pr.target().clone(),
        )
        .with_viewer_authored(ViewerAuthored::from(attention::viewer_is_author(
            pr,
            input.viewer,
        )))
        .with_sequence(found.and_then(|m| m.sequence))
        .with_actor_lines(lines)
        .with_status_line((category == AttentionCategory::Approved).then(|| status_line(item))),
    )
}

fn unanswered_line(activity: attention::Unanswered<'_>) -> Option<ActorLine> {
    let latest = activity.comments.last();
    if let Some(review) = activity.change_request {
        let time = latest.map_or(review.time(), |c| review.time().max(c.time()));
        return Some(ActorLine::changes_requested(
            activity.by.clone(),
            time,
            review.target().clone(),
        ));
    }
    let comment = latest?;
    Some(
        ActorLine::replied(
            activity.by.clone(),
            activity.comments.len() as u32,
            Some(comment.excerpt().to_owned()),
            comment.time(),
            comment.target().clone(),
        )
        .expect("at least one unanswered comment"),
    )
}

fn actor_lines(
    input: &DisplayInput<'_>,
    pr: &PullRequestSnapshot,
    category: AttentionCategory,
) -> Vec<ActorLine> {
    use AttentionCategory::*;
    match category {
        Respond => {
            let mut lines: Vec<_> = attention::unanswered_activity(pr, input.viewer, input.bots)
                .into_iter()
                .filter_map(unanswered_line)
                .collect();
            lines.sort_by_key(|line| Reverse(line.time()));
            lines
        }
        Review | TeamRequest => {
            let request = if category == Review {
                ReviewRequestTarget::Me
            } else {
                ReviewRequestTarget::Team
            };
            vec![ActorLine::review_requested(
                pr.author().clone(),
                request,
                pr.updated_at(),
                pr.target().clone(),
            )]
        }
        Approved => {
            let mut approvals = attention::standing_approvals(pr, input.bots);
            approvals.sort_by_key(|review| Reverse(review.time()));
            let Some(newest) = approvals.first() else {
                return Vec::new();
            };
            let approvers = approvals
                .iter()
                .map(|review| review.reviewer().clone())
                .collect();
            vec![
                ActorLine::approved(approvers, newest.time(), newest.target().clone())
                    .expect("at least one approver"),
            ]
        }
    }
}

fn status_line(item: &DisplayItem<'_>) -> StatusLine {
    let target = item.readiness.open_target(item.pull_request);
    StatusLine::new(item.readiness.clone(), target.clone())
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
            MarkedText::new("#1".into(), vec![]).unwrap(),
            Emphasis::Normal,
            NewActivity::No,
            Muted::No,
            target,
        );
        let key = GroupKey::new("A1".into()).unwrap();
        assert_eq!(
            Group::filtered(key, None, vec![row.clone(), row]),
            Err(ValueError::DuplicatePullRequest)
        );
    }
}
