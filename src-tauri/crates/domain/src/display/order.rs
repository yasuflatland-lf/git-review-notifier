use super::{Collapsed, DisplayTree, Entry, Group, Row, Section, row::build_row};
use crate::{
    attention::{Attention, Muted, MutedRepositories},
    fading::Fading,
    grouping::{
        GroupKey, PatternRule, SeriesProgressIndex, TitleMatch, apply_patterns, sequence_order,
    },
    identity::{KnownBots, PullRequestRef, RepositoryName, Viewer},
    merge_readiness::MergeReadiness,
    pull_request::PullRequestSnapshot,
    search::SearchQuery,
    section::SectionKey,
    settings::{CollapseKey, CollapseState, View},
    time::Timestamp,
};
use std::{cmp::Reverse, collections::BTreeMap};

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
    pub progress: &'a SeriesProgressIndex,
    pub muted: &'a MutedRepositories,
    pub collapse: &'a CollapseState,
    pub view: View,
    pub fading: Fading,
    pub query: &'a SearchQuery,
}

pub fn build(input: &DisplayInput<'_>) -> DisplayTree {
    let mut to_do = BTreeMap::new();
    let mut watching = BTreeMap::new();
    for item in input.items.values() {
        let key = match input.view {
            View::ForYou => SectionKey::Category(item.attention.category()),
            View::ByRepository => {
                SectionKey::Repository(item.pull_request.reference().repository().clone())
            }
        };
        let sections = if item.attention.counted() {
            &mut to_do
        } else {
            &mut watching
        };
        sections.entry(key).or_insert_with(Vec::new).push(item);
    }

    let to_do = build_sections(input, to_do);
    let watching = build_sections(input, watching);
    let matches =
        (!input.query.is_empty()).then(|| to_do.iter().chain(&watching).map(Section::count).sum());
    DisplayTree::new(to_do, watching, matches)
}

fn build_sections(
    input: &DisplayInput<'_>,
    sections: BTreeMap<SectionKey, Vec<&DisplayItem<'_>>>,
) -> Vec<Section> {
    // SectionKey orders categories. The stable sort preserves byte order for
    // repository names that tie after lowercasing.
    let mut shown: Vec<_> = sections
        .into_iter()
        .filter_map(|(key, items)| build_section(input, key, items))
        .collect();
    if input.view == View::ByRepository {
        shown.sort_by_cached_key(|(newest, section)| {
            let SectionKey::Repository(repo) = section.key() else {
                unreachable!("repository view has only repository sections")
            };
            (Reverse((section.count(), *newest)), repo.alphabetical_key())
        });
    }
    shown.into_iter().map(|(_, section)| section).collect()
}

struct GroupHeading {
    key: GroupKey,
    shared_repository: Option<RepositoryName>,
}

struct Batch<'a> {
    heading: Option<GroupHeading>,
    members: Vec<(&'a DisplayItem<'a>, Option<TitleMatch>)>,
}

struct VisibleRow {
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
) -> Option<(Timestamp, Section)> {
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
                Some(VisibleRow { time, row })
            })
            .collect();
        if !rows.is_empty() {
            batches.push((batch.heading, rows));
        }
    }

    let visible_rows = || batches.iter().flat_map(|(_, rows)| rows);
    let newest = visible_rows().map(|row| row.time).max()?;
    let count = visible_rows().count() as u32;
    let muted = input.view == View::ByRepository
        && visible_rows().any(|visible| input.muted.contains(visible.row.pull_request()));

    let mut entries: Vec<_> = batches
        .into_iter()
        .map(|(heading, rows)| build_entry(input, &key, heading, rows))
        .collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    let collapsed = is_collapsed(input, &CollapseKey::Section(key.clone()));
    let section = Section::new(
        key,
        count,
        Muted::from(muted),
        collapsed,
        entries.into_iter().map(|(_, entry)| entry).collect(),
    );
    Some((newest, section))
}

type EntryOrder = (Reverse<Timestamp>, PullRequestRef);

fn build_entry(
    input: &DisplayInput<'_>,
    section: &SectionKey,
    heading: Option<GroupHeading>,
    mut rows: Vec<VisibleRow>,
) -> (EntryOrder, Entry) {
    let (time, reference) = rows
        .iter()
        .map(|visible| (Reverse(visible.time), visible.row.pull_request()))
        .min()
        .expect("a visible batch has rows");
    let order = (time, reference.clone());

    let Some(heading) = heading else {
        return (order, Entry::Row(Box::new(rows.remove(0).row)));
    };

    rows.sort_by(|a, b| {
        sequence_order(a.row.sequence(), b.row.sequence())
            .then_with(|| b.time.cmp(&a.time))
            .then_with(|| a.row.pull_request().cmp(b.row.pull_request()))
    });
    let members: Vec<_> = rows.into_iter().map(|visible| visible.row).collect();
    let progress = if members.iter().all(Row::viewer_authored) {
        input.progress.authored(&heading.key)
    } else if members.iter().any(Row::viewer_authored) {
        None
    } else {
        input.progress.reviewing(&heading.key)
    };
    let group = if input.query.is_empty() {
        let key = CollapseKey::Group(section.clone(), heading.key.clone());
        Group::new(
            heading.key,
            heading.shared_repository,
            members,
            is_collapsed(input, &key),
            progress,
        )
    } else {
        Group::filtered(heading.key, heading.shared_repository, members, progress)
    };
    (
        order,
        Entry::Group(group.expect("a visible group has members")),
    )
}

fn is_collapsed(input: &DisplayInput<'_>, key: &CollapseKey) -> Collapsed {
    Collapsed::from(input.query.is_empty() && input.collapse.keys().contains(key))
}

/// The repository all references share, or nothing.
pub(super) fn shared_repository<'a>(
    mut references: impl Iterator<Item = &'a PullRequestRef>,
) -> Option<RepositoryName> {
    let repository = references.next()?.repository();
    references
        .all(|reference| reference.repository() == repository)
        .then(|| repository.clone())
}
