use super::{
    GitHubSource,
    convert::{self, actor, timestamp},
    listed::{Listed, status},
    response::{self, Context, Detail, PullRequest},
    unavailable,
};
use grn_application::{credentials::SecretToken, errors::SourceError};
use grn_domain::{
    identity::{Host, Login, Viewer},
    open_target::OpenTarget,
    pull_request::{
        CheckResult, CheckRunConclusion, Comment, CommentId, CommentState, Excerpt, FetchedCheck,
        ReviewThread, ThreadComment, ThreadStart,
    },
};
use serde_json::json;
use url::Url;

pub(super) const DETAIL: &str = include_str!("queries/detail.graphql");
// Stop after 1,000 contexts. Keep the previous entry if the result is still incomplete.
const MAX_PAGES: usize = 10;

impl GitHubSource {
    async fn detail_page(
        &self,
        endpoint: &Url,
        token: &SecretToken,
        id: &str,
        cursor: Option<&str>,
    ) -> Result<PullRequest, SourceError> {
        let (data, errors) = self
            .request::<Detail>(
                endpoint,
                token,
                DETAIL,
                "Detail",
                json!({"id":id,"cursor":cursor}),
            )
            .await?;
        if !errors.is_empty() {
            return Err(unavailable("Detail", "incomplete data"));
        }
        Ok(data.node)
    }

    pub(super) async fn detail(
        &self,
        endpoint: &Url,
        token: &SecretToken,
        listed: &Listed,
    ) -> Result<PullRequest, SourceError> {
        let id = &listed.id;
        let mut detail = self.detail_page(endpoint, token, id, None).await?;
        if listed.failing() {
            let contexts = detail.contexts_mut()?;
            for _ in 1..MAX_PAGES {
                if !contexts.page_info.has_next_page {
                    break;
                }
                let cursor = contexts
                    .page_info
                    .end_cursor
                    .as_deref()
                    .ok_or_else(|| unavailable("Detail", "missing check cursor"))?;
                let mut page = self.detail_page(endpoint, token, id, Some(cursor)).await?;
                let next = page.contexts_mut()?;
                contexts.nodes.append(&mut next.nodes);
                std::mem::swap(&mut contexts.page_info, &mut next.page_info);
            }
            if contexts.page_info.has_next_page {
                return Err(unavailable("Detail", "too many check pages"));
            }
        }
        Ok(detail)
    }
}

impl PullRequest {
    fn contexts_mut(&mut self) -> Result<&mut response::Contexts, SourceError> {
        self.commits
            .nodes
            .last_mut()
            .and_then(|head| head.commit.status_check_rollup.as_mut())
            .map(|rollup| &mut rollup.contexts)
            .ok_or_else(|| unavailable("Detail", "missing check contexts"))
    }
}

pub(super) fn comment(item: response::Comment, host: &Host) -> convert::Result<Option<Comment>> {
    let Some(author) = item.author else {
        return Ok(None);
    };
    Ok(Some(Comment::new(
        CommentId::new(item.id),
        actor(author)?,
        timestamp(item.published_at.as_deref().unwrap_or(&item.created_at))?,
        Excerpt::new(&item.body_text),
        OpenTarget::new(&item.url, host)?,
    )))
}

pub(super) fn review_summary(
    item: response::ReviewSummary,
    host: &Host,
) -> convert::Result<Option<Comment>> {
    let (Some(author), Some(submitted_at)) = (item.author, item.submitted_at) else {
        return Ok(None);
    };
    if item.body_text.trim().is_empty() {
        return Ok(None);
    }
    Ok(Some(Comment::new(
        CommentId::new(item.id),
        actor(author)?,
        timestamp(&submitted_at)?,
        Excerpt::new(&item.body_text),
        OpenTarget::new(&item.url, host)?,
    )))
}

fn comment_state(state: Option<&str>) -> CommentState {
    match state {
        Some("PENDING") => CommentState::Pending,
        _ => CommentState::Submitted,
    }
}

pub(super) fn review_thread(
    thread: response::Thread,
    viewer: &Viewer,
    host: &Host,
) -> convert::Result<Option<(CommentId, Option<ReviewThread>)>> {
    let mut raw = thread.comments.nodes;
    let comments: Vec<_> = raw
        .iter()
        .map(|c| {
            let start = c.reply_to.as_ref().map(|first| {
                ThreadStart::new(
                    first
                        .author
                        .as_ref()
                        .and_then(|a| Login::new(&a.login).ok()),
                    comment_state(Some(&first.state)),
                )
            });
            ThreadComment::new(
                CommentId::new(c.id.clone()),
                c.author.as_ref().and_then(|a| Login::new(&a.login).ok()),
                comment_state(c.state.as_deref()),
                start,
            )
        })
        .collect();
    let Some(selection) = ReviewThread::select(&comments, viewer) else {
        return Ok(None);
    };
    let id = comments[selection.last()].id().clone();
    let unresolved = if thread.is_resolved {
        None
    } else {
        comment(raw.swap_remove(selection.last()), host)?
            .map(|last| ReviewThread::new(last, selection.viewer_took_part()))
    };
    Ok(Some((id, unresolved)))
}

pub(super) fn check_run_conclusion(
    value: Option<&str>,
) -> convert::Result<Option<CheckRunConclusion>> {
    let Some(value) = value else {
        return Ok(None);
    };
    Ok(Some(match value {
        "ACTION_REQUIRED" => CheckRunConclusion::ActionRequired,
        "CANCELLED" => CheckRunConclusion::Cancelled,
        "FAILURE" => CheckRunConclusion::Failure,
        "NEUTRAL" => CheckRunConclusion::Neutral,
        "SKIPPED" => CheckRunConclusion::Skipped,
        "STALE" => CheckRunConclusion::Stale,
        "STARTUP_FAILURE" => CheckRunConclusion::StartupFailure,
        "SUCCESS" => CheckRunConclusion::Success,
        "TIMED_OUT" => CheckRunConclusion::TimedOut,
        _ => return Err("unknown check conclusion".into()),
    }))
}

pub(super) fn fetched_checks(
    contexts: Vec<Context>,
    host: &Host,
) -> convert::Result<Vec<FetchedCheck>> {
    let mut checks = Vec::new();
    for context in contexts {
        let (name, result, url) = match context {
            Context::CheckRun {
                name,
                conclusion,
                details_url,
            } => (
                name,
                CheckResult::Run(check_run_conclusion(conclusion.as_deref())?),
                details_url,
            ),
            Context::StatusContext {
                context,
                state,
                target_url,
            } => (context, CheckResult::Status(status(&state)?), target_url),
            Context::Unknown => {
                tracing::warn!("Skipping a GitHub check of an unknown type");
                continue;
            }
        };
        let target = url.and_then(|url| OpenTarget::new(&url, host).ok());
        checks.push(FetchedCheck::new(name, result, target));
    }
    Ok(checks)
}
