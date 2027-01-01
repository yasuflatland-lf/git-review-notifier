use pr_nudger_domain::{
    attention::AttentionCategory, identity::*, language::ShippedLocales, merge_readiness::*,
    open_target::OpenTarget, pull_request::*, section::SectionKey, settings::CollapseKey,
    time::Timestamp,
};

pub fn host() -> Host {
    Host::new("github.com").unwrap()
}

pub fn login(name: &str) -> Login {
    Login::new(name).unwrap()
}

pub fn account(name: &str) -> Account {
    Account::new(host(), login(name))
}

pub fn viewer(name: &str) -> Viewer {
    Viewer::new(account(name))
}

/// A bot when the name ends with "[bot]", otherwise a human. The avatar URL is empty.
pub fn actor(name: &str) -> Actor {
    let kind = if name.ends_with("[bot]") {
        ActorKind::Bot
    } else {
        ActorKind::Human
    };
    Actor::new(login(name), kind, String::new())
}

pub fn repository(name: &str) -> RepositoryName {
    RepositoryName::new("acme".into(), name.into()).unwrap()
}

pub fn reference(name: &str, number: u32) -> PullRequestRef {
    PullRequestRef::new(host(), repository(name), number).unwrap()
}

pub fn target(path: &str) -> OpenTarget {
    OpenTarget::new(&format!("https://github.com/acme/{path}"), &host()).unwrap()
}

/// The comment opens `target(id)`.
pub fn review_thread(id: &str, author: &str, time: i64, excerpt: &str) -> ReviewThread {
    ReviewThread::new(comment(id, author, time, excerpt), ViewerTookPart::No)
}

pub fn comment(id: &str, author: &str, time: i64, excerpt: &str) -> Comment {
    Comment::new(
        CommentId::new(id.into()),
        actor(author),
        Timestamp::new(time),
        Excerpt::new(excerpt),
        target(id),
    )
}

/// The review opens `target(id)`.
pub fn opinion(id: &str, reviewer: &str, time: i64, verdict: ReviewVerdict) -> ReviewOpinion {
    ReviewOpinion::new(
        ReviewId::new(id.into()),
        actor(reviewer),
        verdict,
        Timestamp::new(time),
        target(id),
    )
}

/// Not a draft, mergeable, clean, no review decision, no checks.
/// Opens `target("{repository}/pull/{number}")`.
pub fn pull_request(
    repository: &str,
    number: u32,
    author: &str,
    title: &str,
    updated_at: i64,
) -> PullRequestSnapshot {
    PullRequestSnapshot::new(
        reference(repository, number),
        title.into(),
        target(&format!("{repository}/pull/{number}")),
        actor(author),
        false,
        Timestamp::new(updated_at),
        MergeInputs::new(
            ConflictState::Mergeable,
            MergeState::Clean,
            None,
            CheckRollup::None,
        ),
    )
}

pub const READY: MergeReadiness = MergeReadiness::Ready {
    non_required_check_failed: false,
};

pub fn blocked(items: Vec<Blocker>) -> MergeReadiness {
    MergeReadiness::Blocked(Blockers::new(items).unwrap())
}

pub fn waiting(items: Vec<WaitReason>) -> MergeReadiness {
    MergeReadiness::Waiting(WaitReasons::new(items).unwrap())
}

pub fn shipped_locales(tags: &[&str]) -> ShippedLocales {
    ShippedLocales::new(tags.iter().map(|&tag| tag.into()).collect()).unwrap()
}

pub fn collapse_key() -> CollapseKey {
    CollapseKey::Section(SectionKey::Category(AttentionCategory::Review))
}

pub fn check_failure() -> FailedChecks {
    FailedChecks::new(vec![
        FailedCheck::new("lint".into(), target("lint")).unwrap(),
    ])
    .unwrap()
}

pub fn with_checks(
    author: &str,
    draft: bool,
    state: MergeState,
    rollup: CheckRollup,
) -> PullRequestSnapshot {
    request_with_inputs(
        author,
        MergeInputs::new(ConflictState::Mergeable, state, None, rollup),
        draft,
    )
}

pub fn with_merge_inputs(inputs: MergeInputs, draft: bool) -> PullRequestSnapshot {
    request_with_inputs("sora", inputs, draft)
}

fn request_with_inputs(author: &str, inputs: MergeInputs, draft: bool) -> PullRequestSnapshot {
    PullRequestSnapshot::new(
        reference("repo", 1),
        "Fix".into(),
        target("repo/pull/1"),
        actor(author),
        draft,
        Timestamp::new(10),
        inputs,
    )
}

pub fn participated_thread(id: &str, author: &str, time: i64) -> ReviewThread {
    ReviewThread::new(comment(id, author, time, id), ViewerTookPart::Yes)
}
