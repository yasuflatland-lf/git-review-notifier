use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
pub struct Envelope {
    pub data: Option<Value>,
    #[serde(default)]
    pub errors: Vec<GraphError>,
}

#[derive(Deserialize)]
pub struct GraphError {
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub message: Option<String>,
    pub path: Option<Vec<Value>>,
}

#[derive(Deserialize)]
pub struct Nodes<T> {
    pub nodes: Vec<T>,
}

#[derive(Deserialize)]
pub struct List {
    pub viewer: LoginOnly,
    pub authored: Nodes<Value>,
    pub requested: Nodes<Value>,
    pub reviewed: Nodes<Value>,
}

#[derive(Deserialize)]
pub struct LoginOnly {
    pub login: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    #[serde(rename = "__typename")]
    pub kind: String,
    pub id: String,
    pub url: String,
    pub title: String,
    pub is_draft: bool,
    pub updated_at: String,
    pub author: Option<Author>,
    pub review_requests: Nodes<Request>,
    pub latest_opinionated_reviews: Nodes<Review>,
    pub review_decision: Option<String>,
    pub mergeable: String,
    pub merge_state_status: String,
    pub total_comments_count: Option<u32>,
    pub review_threads: Nodes<ThreadState>,
    pub recent_commits: Nodes<Head<RecentCommit>>,
    pub commits: Nodes<Head<Commit>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Author {
    #[serde(rename = "__typename")]
    pub kind: String,
    pub login: String,
    pub avatar_url: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    pub requested_reviewer: Option<Reviewer>,
}

#[derive(Deserialize)]
#[serde(tag = "__typename")]
pub enum Reviewer {
    User {
        login: String,
    },
    Team,
    EnterpriseTeam,
    Mannequin,
    Bot,
    #[serde(other)]
    Unknown,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Review {
    pub id: String,
    pub state: String,
    pub submitted_at: Option<String>,
    pub url: String,
    pub author: Option<Author>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThreadState {
    pub is_resolved: bool,
}

#[derive(Deserialize)]
pub struct Head<T> {
    pub commit: T,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentCommit {
    pub committed_date: String,
    pub committed_via_web: bool,
    pub author: Option<GitActor>,
    pub committer: Option<GitActor>,
    pub parents: Parents,
}

#[derive(Deserialize)]
pub struct GitActor {
    pub user: Option<LoginOnly>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Parents {
    pub total_count: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Commit {
    pub status_check_rollup: Option<State>,
}

#[derive(Deserialize)]
pub struct State {
    pub state: String,
}

#[derive(Deserialize)]
pub struct Detail {
    pub node: PullRequest,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerReview {
    pub state: String,
    pub submitted_at: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PullRequest {
    pub viewer_latest_review: Option<ViewerReview>,
    pub review_threads: Nodes<Thread>,
    pub comments: Nodes<Comment>,
    pub summary_reviews: Nodes<ReviewSummary>,
    pub commits: Nodes<Head<Checks>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewSummary {
    pub id: String,
    pub body_text: String,
    pub submitted_at: Option<String>,
    pub url: String,
    pub author: Option<Author>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Thread {
    pub is_resolved: bool,
    pub comments: Nodes<Comment>,
}

#[derive(Deserialize)]
pub struct ReplyTo {
    pub state: String,
    pub author: Option<LoginOnly>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    pub reply_to: Option<ReplyTo>,
    pub state: Option<String>,
    pub id: String,
    pub created_at: String,
    #[serde(default)]
    pub published_at: Option<String>,
    pub body_text: String,
    pub url: String,
    pub author: Option<Author>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Checks {
    pub status_check_rollup: Option<Rollup>,
}

#[derive(Deserialize)]
pub struct Rollup {
    pub contexts: Contexts,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Contexts {
    pub page_info: PageInfo,
    pub nodes: Vec<Context>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageInfo {
    pub has_next_page: bool,
    pub end_cursor: Option<String>,
}

#[derive(Deserialize)]
#[serde(tag = "__typename", rename_all_fields = "camelCase")]
pub enum Context {
    CheckRun {
        name: String,
        conclusion: Option<String>,
        details_url: Option<String>,
    },
    #[expect(
        clippy::enum_variant_names,
        reason = "Matches GitHub's GraphQL type name"
    )]
    StatusContext {
        context: String,
        state: String,
        target_url: Option<String>,
    },
    #[serde(other)]
    Unknown,
}
