use super::{
    ActorLine, DisplayInput, DisplayItem, NewActivity, PreviewRows, ReferenceText, RepositoryText,
    Row, StatusLine, ViewerAuthored, actor_lines::actor_lines, order::shared_repository,
};
use crate::{
    attention::{self, AttentionCategory, Muted, MutedRepositories},
    grouping::{PreviewGroup, TitleMatch},
    marked_text::MarkedText,
    merge_readiness::{MergeReadiness, early_blockers},
    search::{SearchableFields, match_fields},
    settings::View,
    tracking::TrackedPullRequests,
};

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

fn reference_text(
    with_repository: bool,
    repository: MarkedText,
    number: MarkedText,
) -> ReferenceText {
    let repository = if with_repository {
        RepositoryText::from_full_name(repository)
    } else {
        None
    };
    ReferenceText::new(repository, number)
}

pub(super) fn build_row(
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
    let status = status_line(item, input.bots);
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
    let row = Row::new(
        reference.clone(),
        title,
        reference_text,
        NewActivity::from(item.has_new_activity),
        Muted::from(for_you && input.muted.contains(reference)),
        pr.target().clone(),
    )
    .with_viewer_authored(ViewerAuthored::from(attention::viewer_is_author(
        pr,
        input.viewer,
    )))
    .with_sequence(found.and_then(|m| m.sequence))
    .with_lines(lines, status, pr.updated_at());
    Some(if input.query.is_empty() {
        row.with_fading(input.fading)
    } else {
        row
    })
}

fn status_line(item: &DisplayItem<'_>, bots: &crate::identity::KnownBots) -> Option<StatusLine> {
    let readiness = match item.attention.category() {
        AttentionCategory::Approved
        | AttentionCategory::Review
        | AttentionCategory::TeamRequest => item.readiness.clone(),
        AttentionCategory::Respond
            if attention::standing_approvals(item.pull_request, bots).is_empty() =>
        {
            MergeReadiness::Blocked(early_blockers(item.pull_request, item.readiness)?)
        }
        AttentionCategory::Respond if matches!(item.readiness, MergeReadiness::Blocked(_)) => {
            item.readiness.clone()
        }
        AttentionCategory::Respond | AttentionCategory::ReviewFollowUp => return None,
    };
    let target = readiness.open_target(item.pull_request).clone();
    Some(StatusLine::new(readiness, target))
}
