use super::{
    GitHubSource,
    convert::{Result as Converted, actor, status, timestamp},
    response::{self, Context, Detail, PullRequest},
    unavailable,
};
use pr_nudger_application::{credentials::SecretToken, errors::SourceError};
use pr_nudger_domain::{
    identity::{Host, Login, Viewer},
    open_target::OpenTarget,
    pull_request::{
        CheckResult, CheckRunConclusion as Conclusion, Comment, CommentId, CommentState, Excerpt,
        FetchedCheck, ReviewThread, StatusState, ThreadComment, ThreadStart,
    },
    time::Timestamp,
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
        let variables = json!({"id":id,"cursor":cursor});
        let (data, errors) = self
            .request::<Detail>(endpoint, token, DETAIL, "Detail", variables)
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
        id: &str,
        rollup: Option<StatusState>,
    ) -> Result<PullRequest, SourceError> {
        let mut detail = self.detail_page(endpoint, token, id, None).await?;
        if rollup.is_some_and(StatusState::is_failing) {
            let contexts = detail.contexts_mut()?;
            for _ in 1..MAX_PAGES {
                if !contexts.page_info.has_next_page {
                    break;
                }
                let Some(cursor) = contexts.page_info.end_cursor.as_deref() else {
                    return Err(unavailable("Detail", "missing check cursor"));
                };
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

fn comment(item: response::Comment, host: &Host) -> Converted<Option<Comment>> {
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

fn review_summary(item: response::ReviewSummary, host: &Host) -> Converted<Option<Comment>> {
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

fn review_thread(
    thread: response::Thread,
    viewer: &Viewer,
    host: &Host,
) -> Converted<Option<(CommentId, Option<ReviewThread>)>> {
    let mut raw = thread.comments.nodes;
    let comments: Vec<_> = raw
        .iter()
        .map(|c| {
            let start = c.reply_to.as_ref().map(|first| {
                let author = first
                    .author
                    .as_ref()
                    .and_then(|a| Login::new(&a.login).ok());
                ThreadStart::new(author, comment_state(Some(&first.state)))
            });
            let author = c.author.as_ref().and_then(|a| Login::new(&a.login).ok());
            let state = comment_state(c.state.as_deref());
            ThreadComment::new(CommentId::new(c.id.clone()), author, state, start)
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

pub(super) fn check_run_conclusion(value: Option<&str>) -> Converted<Option<Conclusion>> {
    let Some(value) = value else { return Ok(None) };
    Ok(Some(match value {
        "ACTION_REQUIRED" => Conclusion::ActionRequired,
        "CANCELLED" => Conclusion::Cancelled,
        "FAILURE" => Conclusion::Failure,
        "NEUTRAL" => Conclusion::Neutral,
        "SKIPPED" => Conclusion::Skipped,
        "STALE" => Conclusion::Stale,
        "STARTUP_FAILURE" => Conclusion::StartupFailure,
        "SUCCESS" => Conclusion::Success,
        "TIMED_OUT" => Conclusion::TimedOut,
        _ => return Err("unknown check conclusion".into()),
    }))
}

fn fetched_checks(contexts: Vec<Context>, host: &Host) -> Converted<Vec<FetchedCheck>> {
    let mut checks = Vec::new();
    for context in contexts {
        let (name, result, url) = match context {
            Context::CheckRun {
                name,
                conclusion,
                details_url,
            } => {
                let result = CheckResult::Run(check_run_conclusion(conclusion.as_deref())?);
                (name, result, details_url)
            }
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

pub(super) struct Detailed {
    pub(super) threads: Vec<ReviewThread>,
    /// The selected comment of every fetched thread, resolved or not.
    pub(super) thread_ids: Vec<CommentId>,
    pub(super) top_level_comments: Vec<Comment>,
    pub(super) viewer_latest_review: Option<Timestamp>,
    pub(super) checks: Option<Vec<FetchedCheck>>,
}

impl Detailed {
    pub(super) fn new(
        mut detail: response::PullRequest,
        viewer: &Viewer,
        host: &Host,
        rollup: Option<StatusState>,
    ) -> Converted<Self> {
        let mut thread_ids = Vec::new();
        let mut threads = Vec::new();
        for thread in detail.review_threads.nodes {
            if let Some((id, unresolved)) = review_thread(thread, viewer, host)? {
                thread_ids.push(id);
                threads.extend(unresolved);
            }
        }
        let comments = detail.comments.nodes.into_iter();
        let reviews = detail.summary_reviews.nodes.into_iter();
        let mut top = comments
            .filter_map(|c| comment(c, host).transpose())
            .chain(reviews.filter_map(|r| review_summary(r, host).transpose()))
            .collect::<Converted<Vec<_>>>()?;
        top.sort_by_key(Comment::time);
        let viewer_latest_review = match detail.viewer_latest_review {
            Some(r) if r.state != "PENDING" => {
                r.submitted_at.as_deref().map(timestamp).transpose()?
            }
            _ => None,
        };
        let checks = if rollup.is_some_and(StatusState::is_failing) {
            let head = detail.commits.nodes.pop();
            let rollup = head.and_then(|h| h.commit.status_check_rollup);
            let contexts = rollup.map_or_else(Vec::new, |r| r.contexts.nodes);
            Some(fetched_checks(contexts, host)?)
        } else {
            None
        };
        Ok(Self {
            threads,
            thread_ids,
            top_level_comments: top,
            viewer_latest_review,
            checks,
        })
    }
}
