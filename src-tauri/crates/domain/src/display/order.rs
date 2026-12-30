use super::{Collapsed, DisplayTree, Entry, Group, Row, Section, row::build_row};
use crate::{
    attention::{Attention, AttentionCategory, Muted, MutedRepositories},
    grouping::{GroupKey, PatternRule, TitleMatch, apply_patterns, sequence_order},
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

/// The repository all references share, or nothing.
pub(super) fn shared_repository<'a>(
    mut references: impl Iterator<Item = &'a PullRequestRef>,
) -> Option<RepositoryName> {
    let repository = references.next()?.repository();
    references
        .all(|reference| reference.repository() == repository)
        .then(|| repository.clone())
}
