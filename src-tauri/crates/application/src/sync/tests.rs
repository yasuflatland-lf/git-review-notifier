use super::*;
use crate::{
    credentials::{Credentials, SecretToken},
    errors::StoreError,
    ports::RenewError,
    session::SyncStatus,
    testing::{
        AuthenticationCall, Doubles, ScreenEventsCall, SettingsStoreCall, SnapshotStoreCall,
        fixtures::{account, credentials},
    },
};
use grn_domain::{
    activity::{AbsenceSummary, ApprovalStatus},
    grouping::{GroupKey, PatternKind, PatternList, PatternRule},
    identity::{Actor, ActorKind, Login, PullRequestRef, RepositoryName, Viewer},
    language::ShippedLocales,
    merge_readiness::{Blocker, WaitReason, WaitReasons},
    notification::{NotificationContent, NotificationTarget, ReviewRequestScope},
    open_target::OpenTarget,
    pull_request::{
        CheckRollup, Comment, CommentId, ConflictState, MergeInputs, MergeState, ReviewDecision,
        ReviewId, ReviewOpinion, ReviewRequestTarget, ReviewThread, ReviewVerdict, ViewerTookPart,
    },
    time::Timestamp,
};

async fn sync(ports: &Ports, session: &mut Session) -> SyncOutcome {
    let Some(request) = begin(ports, session).await else {
        return SyncOutcome::Failed(SyncFailure::LoginRevoked);
    };
    let response = fetch(ports, &request).await;
    let previous = session.signed_in().unwrap().sync().failure.clone();
    finish(
        ports,
        session,
        request,
        response,
        |outcome, _| match outcome {
            SyncOutcome::Succeeded => None,
            SyncOutcome::Failed(_) => previous,
        },
    )
    .await
    .unwrap()
}

fn signed_in() -> Session {
    crate::testing::signed_in_for(account(), crate::testing::english())
}

fn setup() -> (Doubles, Session) {
    let d = Doubles::default();
    d.clock.set(Timestamp::new(60_000));
    d.credential_store.load.push(Ok(Some(credentials())));
    (d, signed_in())
}

fn actor(name: &str, kind: ActorKind) -> Actor {
    Actor::new(Login::new(name).unwrap(), kind, String::new())
}

fn request(number: u32, author: Actor, state: MergeState) -> PullRequestSnapshot {
    pull_request(
        number,
        author,
        MergeInputs::new(ConflictState::Mergeable, state, None, CheckRollup::Passing),
    )
    .with_reviews(vec![ReviewRequestTarget::Me], vec![])
}

fn pull_request(number: u32, author: Actor, inputs: MergeInputs) -> PullRequestSnapshot {
    let repo = RepositoryName::new("acme".into(), "api".into()).unwrap();
    let host = account().host().clone();
    PullRequestSnapshot::new(
        PullRequestRef::new(host.clone(), repo, number).unwrap(),
        format!("OPS-17 part {number}"),
        OpenTarget::new(&format!("https://github.com/acme/api/pull/{number}"), &host).unwrap(),
        author,
        false,
        Timestamp::new(40_000),
        inputs,
    )
}

fn review(number: u32, author: &str) -> PullRequestSnapshot {
    request(number, actor(author, ActorKind::Human), MergeState::Clean)
}

fn fetched(requests: Vec<PullRequestSnapshot>) -> Fetched {
    Fetched {
        departed: Vec::new(),
        snapshot: Snapshot::new(Timestamp::new(59_000), Viewer::new(account()), requests).unwrap(),
        truncated: false,
    }
}

fn previous(session: &mut Session, requests: Vec<PullRequestSnapshot>) {
    previous_with_readiness(
        session,
        requests,
        MergeReadiness::Ready {
            non_required_check_failed: false,
        },
    );
}

fn previous_with_readiness(
    session: &mut Session,
    requests: Vec<PullRequestSnapshot>,
    readiness: MergeReadiness,
) {
    let tracked = session.signed_in_mut().unwrap().tracked_mut();
    let snapshot = Snapshot::new(Timestamp::new(10_000), Viewer::new(account()), requests).unwrap();
    let readiness = snapshot
        .pull_requests()
        .keys()
        .map(|r| (r.clone(), readiness.clone()))
        .collect();
    tracked
        .record_sync(snapshot, readiness, Default::default())
        .unwrap();
    session.signed_in_mut().unwrap().sync_mut().last_success = Some(Timestamp::new(10_000));
}

fn success_phases(d: &Doubles) -> [SyncPhase; 2] {
    let calls = d.screen_events.calls.get();
    let [
        ScreenEventsCall::PanelChanged(start),
        ScreenEventsCall::PanelChanged(end),
        ScreenEventsCall::SettingsChanged(_),
    ] = calls.as_slice()
    else {
        panic!("expected two panel updates followed by settings");
    };
    [start.sync.phase.clone(), end.sync.phase.clone()]
}

fn phases(d: &Doubles) -> Vec<SyncPhase> {
    d.screen_events
        .calls
        .get()
        .into_iter()
        .map(|event| match event {
            ScreenEventsCall::PanelChanged(panel) => panel.sync.phase,
            ScreenEventsCall::SettingsChanged(_) => panic!("unexpected settings publish"),
        })
        .collect()
}

#[tokio::test]
async fn first_sync_summarizes_counted_requests_and_publishes_success() {
    let (d, _) = setup();
    let mut session = crate::testing::signed_in_for(
        account(),
        ShippedLocales::new(vec!["en".into(), "ja".into()]).unwrap(),
    );
    d.system_languages.set(vec!["ja-JP".into()]);
    session.signed_in_mut().unwrap().sync_mut().failure = Some(SyncFailure::Offline);
    let mut result = fetched(vec![review(1, "kai"), review(2, "lee")]);
    result.truncated = true;
    d.pull_request_source.fetch.push(Ok(result.clone()));
    assert_eq!(sync(&d.ports(), &mut session).await, SyncOutcome::Succeeded);
    assert_eq!(success_phases(&d), [SyncPhase::FirstSync, SyncPhase::Idle]);
    let calls = d.notifier.calls.get();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0].0.content(),
        &NotificationContent::AbsenceSummary(AbsenceSummary::new(2).unwrap())
    );
    assert_eq!(calls[0].0.target(), &NotificationTarget::Panel);
    assert_eq!(calls[0].1.tag(), "ja");
    let ScreenEventsCall::PanelChanged(panel) = &d.screen_events.calls.get()[1] else {
        panic!()
    };
    assert!(panel.truncated);
    assert_eq!(
        panel.sync,
        SyncStatus {
            last_success: Some(Timestamp::new(60_000)),
            ..Default::default()
        }
    );
    assert_eq!(d.tray.calls.get()[1].0.badge.count(), 2);
    let tracked = session.signed_in().unwrap().tracked();
    assert_eq!(tracked.snapshot(), Some(&result.snapshot));
    assert!(tracked.event_times().is_empty());
    assert_eq!(
        d.snapshot_store.calls.get(),
        [SnapshotStoreCall::Save(Box::new(tracked.clone()))]
    );
}

#[tokio::test]
async fn later_sync_keeps_computing_readiness_and_notifies_once_per_new_request() {
    let (d, mut session) = setup();
    previous(&mut session, vec![review(1, "kai")]);
    let old = request(1, actor("kai", ActorKind::Human), MergeState::Unknown);
    let new = [review(2, "lee"), review(3, "pat")];
    d.pull_request_source.fetch.push(Ok(fetched(vec![
        old.clone(),
        new[0].clone(),
        new[1].clone(),
    ])));
    assert_eq!(sync(&d.ports(), &mut session).await, SyncOutcome::Succeeded);
    assert_eq!(success_phases(&d), [SyncPhase::Syncing, SyncPhase::Idle]);
    let tracked = session.signed_in().unwrap().tracked();
    assert_eq!(
        tracked.readiness()[old.reference()],
        MergeReadiness::Ready {
            non_required_check_failed: false
        }
    );
    assert!(!tracked.has_new_activity(old.reference()));
    let calls = d.notifier.calls.get();
    assert_eq!(calls.len(), 2);
    for ((notification, _), pr) in calls.iter().zip(new) {
        assert_eq!(
            notification.target(),
            &NotificationTarget::Open(pr.target().clone())
        );
        assert_eq!(
            tracked.event_times()[pr.reference()],
            Timestamp::new(60_000)
        );
    }
    assert!(d.tray.calls.get()[1].0.new_activity);
}

#[tokio::test]
async fn review_follow_up_only_notifies_for_a_pull_request_in_the_previous_snapshot() {
    use grn_domain::{
        attention::AttentionCategory, notification::NotificationIcon, section::SectionKey,
    };

    let pr = review(1, "kai").with_reviews(vec![], vec![]);
    let comment = |id: &str, author, time| {
        Comment::new(
            CommentId::new(id.into()),
            author,
            Timestamp::new(time),
            String::new(),
            pr.target().clone(),
        )
    };
    let mine = comment(
        "mine",
        actor(account().login().as_str(), ActorKind::Human),
        5_000,
    );
    let reply = comment("reply", actor("kai", ActorKind::Human), 8_000);
    let before = pr
        .clone()
        .with_comments(
            vec![ReviewThread::new(mine.clone(), ViewerTookPart::Yes)],
            vec![],
        )
        .with_seen_ids([mine.id().clone()].into(), Default::default());
    let current = pr
        .with_comments(
            vec![ReviewThread::new(reply.clone(), ViewerTookPart::Yes)],
            vec![],
        )
        .with_seen_ids(
            [mine.id().clone(), reply.id().clone()].into(),
            Default::default(),
        );

    for known in [false, true] {
        let (d, mut session) = setup();
        previous(
            &mut session,
            if known { vec![before.clone()] } else { vec![] },
        );
        let result = fetched(vec![current.clone()]);
        d.pull_request_source.fetch.push(Ok(result.clone()));
        assert_eq!(sync(&d.ports(), &mut session).await, SyncOutcome::Succeeded);
        let tracked = session.signed_in().unwrap().tracked();
        assert_eq!(tracked.snapshot(), Some(&result.snapshot));
        assert_eq!(
            d.snapshot_store.calls.get(),
            [SnapshotStoreCall::Save(Box::new(tracked.clone()))]
        );
        let panel = crate::testing::panel(&session);
        assert_eq!(
            panel.tree.watching()[0].key(),
            &SectionKey::Category(AttentionCategory::ReviewFollowUp)
        );
        let calls = d.notifier.calls.get();
        if known {
            assert_eq!(calls.len(), 1);
            assert_eq!(calls[0].0.icon(), NotificationIcon::Reply);
            assert!(tracked.event_times().contains_key(current.reference()));
        } else {
            assert!(calls.is_empty());
            assert!(tracked.event_times().is_empty());
        }
    }
}

fn approved(state: MergeState) -> PullRequestSnapshot {
    let pr = pull_request(
        1,
        actor(account().login().as_str(), ActorKind::Human),
        MergeInputs::new(
            ConflictState::Mergeable,
            state,
            Some(ReviewDecision::Approved),
            CheckRollup::Passing,
        ),
    );
    let id = ReviewId::new("approval".into());
    let approval = ReviewOpinion::new(
        id.clone(),
        actor("kai", ActorKind::Human),
        ReviewVerdict::Approved,
        Timestamp::new(5_000),
        pr.target().clone(),
    );
    pr.with_reviews(vec![], vec![approval])
        .with_seen_ids(Default::default(), [id].into())
}

#[tokio::test]
async fn stored_waiting_to_clean_notifies_once_that_the_request_became_mergeable() {
    let (d, mut session) = setup();
    let pr = approved(MergeState::Clean);
    let waiting =
        MergeReadiness::Waiting(WaitReasons::new(vec![WaitReason::ChecksRunning]).unwrap());
    previous_with_readiness(&mut session, vec![pr.clone()], waiting);
    d.pull_request_source
        .fetch
        .push(Ok(fetched(vec![pr.clone()])));
    assert_eq!(sync(&d.ports(), &mut session).await, SyncOutcome::Succeeded);
    let calls = d.notifier.calls.get();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0].0.content(),
        &NotificationContent::BecameMergeable {
            reference: pr.reference().clone(),
            title: pr.title().into()
        }
    );
}

#[tokio::test]
async fn stored_ready_to_dirty_notifies_once_that_the_request_became_blocked() {
    let (d, mut session) = setup();
    let pr = approved(MergeState::Dirty);
    previous(&mut session, vec![pr.clone()]);
    d.pull_request_source
        .fetch
        .push(Ok(fetched(vec![pr.clone()])));
    assert_eq!(sync(&d.ports(), &mut session).await, SyncOutcome::Succeeded);
    let calls = d.notifier.calls.get();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0].0.content(),
        &NotificationContent::BecameBlocked {
            approval: ApprovalStatus::Approved,
            reference: pr.reference().clone(),
            title: pr.title().into(),
            blocker: Blocker::Conflict
        }
    );
}

#[tokio::test]
async fn exactly_five_minutes_since_fetch_summarizes_and_records_new_activity() {
    let (d, mut session) = setup();
    previous(&mut session, vec![]);
    let now = Timestamp::new(310_000);
    d.clock.set(now);
    let pr = review(1, "kai");
    d.pull_request_source
        .fetch
        .push(Ok(fetched(vec![pr.clone()])));
    assert_eq!(sync(&d.ports(), &mut session).await, SyncOutcome::Succeeded);
    let calls = d.notifier.calls.get();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0].0.content(),
        &NotificationContent::AbsenceSummary(AbsenceSummary::new(1).unwrap())
    );
    assert_eq!(
        session.signed_in().unwrap().tracked().event_times()[pr.reference()],
        now
    );
}

#[tokio::test]
async fn muted_activity_is_saved_but_silent_and_uncounted() {
    let (d, mut session) = setup();
    previous(&mut session, vec![]);
    let pr = review(1, "lee");
    session.signed_in_mut().unwrap().settings_mut().mute(
        account().host().clone(),
        pr.reference().repository().clone(),
    );
    d.pull_request_source
        .fetch
        .push(Ok(fetched(vec![pr.clone()])));
    assert_eq!(sync(&d.ports(), &mut session).await, SyncOutcome::Succeeded);
    assert!(
        session
            .signed_in()
            .unwrap()
            .tracked()
            .has_new_activity(pr.reference())
    );
    assert!(d.notifier.calls.get().is_empty());
    let tray = &d.tray.calls.get()[1].0;
    assert_eq!(tray.badge.count(), 0);
    assert!(!tray.new_activity);
}

#[tokio::test]
async fn matching_titles_group_requests_from_the_same_author() {
    let (d, mut session) = setup();
    previous(&mut session, vec![]);
    session
        .signed_in_mut()
        .unwrap()
        .settings_mut()
        .set_patterns(
            PatternList::new(vec![PatternRule::new(
                PatternKind::FillInTemplate,
                "OPS-{id}".into(),
                true,
            )])
            .unwrap(),
        );
    let first = review(1, "lee");
    d.pull_request_source
        .fetch
        .push(Ok(fetched(vec![first.clone(), review(2, "lee")])));
    assert_eq!(sync(&d.ports(), &mut session).await, SyncOutcome::Succeeded);
    let calls = d.notifier.calls.get();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0].0.content(),
        &NotificationContent::ReviewRequests {
            actor: first.author().clone(),
            count: 2,
            scope: ReviewRequestScope::Group(
                GroupKey::new("OPS-17".into()).unwrap(),
                first.reference().repository().clone()
            )
        }
    );
}

#[tokio::test]
async fn records_each_bot_source_once_and_preserves_trust() {
    let (d, mut session) = setup();
    let bot = |name: &str| actor(name, ActorKind::Bot);
    let pr = request(1, bot("author"), MergeState::Clean);
    let target = pr.target().clone();
    let at = Timestamp::new(30_000);
    let opinion = ReviewOpinion::new(
        ReviewId::new("r".into()),
        bot("reviewer"),
        ReviewVerdict::Approved,
        at,
        target.clone(),
    );
    let comment = |name: &str| {
        Comment::new(
            CommentId::new(name.into()),
            bot(name),
            at,
            String::new(),
            target.clone(),
        )
    };
    let pr = pr.with_reviews(vec![], vec![opinion]).with_comments(
        vec![ReviewThread::new(comment("thread"), ViewerTookPart::No)],
        vec![comment("top")],
    );
    let result = fetched(vec![pr]);
    d.pull_request_source.fetch.push(Ok(result.clone()));
    assert_eq!(sync(&d.ports(), &mut session).await, SyncOutcome::Succeeded);
    let settings = session.signed_in_mut().unwrap().settings_mut();
    let names = ["author", "reviewer", "thread", "top"];
    assert_eq!(
        settings.known_bots().bots(),
        &names.map(|name| (Login::new(name).unwrap(), false)).into()
    );
    let saved = SettingsStoreCall::Save(Box::new(settings.clone()));
    let trusted = Login::new("author").unwrap();
    settings.set_bot_treatment(&trusted, true).unwrap();
    d.credential_store.load.push(Ok(Some(credentials())));
    d.pull_request_source.fetch.push(Ok(result));
    assert_eq!(sync(&d.ports(), &mut session).await, SyncOutcome::Succeeded);
    assert!(session.signed_in().unwrap().settings().known_bots().bots()[&trusted]);
    assert_eq!(d.settings_store.calls.get(), [saved]);
}

fn reject(d: &Doubles, renewal: Result<Credentials, RenewError>) {
    d.pull_request_source
        .fetch
        .push(Err(SourceError::Unauthorized));
    d.credential_store.load.push(Ok(Some(credentials())));
    d.authentication.renew.push(renewal);
}

#[tokio::test]
async fn retries_with_renewed_token_and_the_same_snapshot() {
    let (d, mut session) = setup();
    previous(&mut session, vec![review(1, "lee")]);
    let old = session.snapshot().cloned();
    let renewed = Credentials {
        access_token: SecretToken::new("renewed".into()),
        ..credentials()
    };
    reject(&d, Ok(renewed.clone()));
    d.pull_request_source.fetch.push(Ok(fetched(vec![])));
    assert_eq!(sync(&d.ports(), &mut session).await, SyncOutcome::Succeeded);
    assert_eq!(
        d.pull_request_source.calls.get(),
        [
            (account(), credentials().access_token, old.clone()),
            (account(), renewed.access_token, old)
        ]
    );
}

#[tokio::test]
async fn a_token_renewed_in_this_sync_is_not_renewed_again() {
    let d = Doubles::default();
    let mut session = signed_in();
    d.clock.set(Timestamp::new(1_000));
    d.credential_store.load.push(Ok(Some(Credentials {
        expires_at: Some(Timestamp::new(61_000)),
        ..credentials()
    })));
    let renewed = Credentials {
        access_token: SecretToken::new("renewed".into()),
        refresh_token: Some(SecretToken::new("renewed-refresh".into())),
        expires_at: Some(Timestamp::new(900_000)),
        ..credentials()
    };
    d.authentication.renew.push(Ok(renewed.clone()));
    d.authentication.renew.push(Ok(renewed.clone()));
    d.pull_request_source
        .fetch
        .push(Err(SourceError::Unauthorized));
    d.pull_request_source.fetch.push(Ok(fetched(vec![])));

    assert_eq!(
        sync(&d.ports(), &mut session).await,
        SyncOutcome::Failed(SyncFailure::LoginRevoked)
    );
    assert!(matches!(
        d.authentication.calls.get().as_slice(),
        [AuthenticationCall::Renew(..)]
    ));
    assert_eq!(
        d.pull_request_source.calls.get(),
        [(account(), renewed.access_token, None)]
    );
}

async fn assert_failure(d: &Doubles, expected: SyncFailure) {
    let mut session = signed_in();
    session.signed_in_mut().unwrap().set_truncated(true);
    previous(&mut session, vec![review(1, "lee")]);
    session.signed_in_mut().unwrap().sync_mut().failure = Some(SyncFailure::GitHubFailing);
    let before = session.clone();
    assert_eq!(
        sync(&d.ports(), &mut session).await,
        SyncOutcome::Failed(expected)
    );
    assert_eq!(session, before);
    assert_eq!(phases(d), [SyncPhase::Syncing, SyncPhase::Idle]);
    assert!(d.snapshot_store.calls.get().is_empty());
    assert!(d.settings_store.calls.get().is_empty());
    assert!(d.notifier.calls.get().is_empty());
}

fn other_account() -> Account {
    Account::new(account().host().clone(), Login::new("other").unwrap())
}

#[tokio::test]
async fn a_snapshot_for_another_viewer_fails_without_applying_changes() {
    let (d, _) = setup();
    let pr = request(2, actor("bot", ActorKind::Bot), MergeState::Clean);
    d.pull_request_source.fetch.push(Ok(Fetched {
        departed: Vec::new(),
        snapshot: Snapshot::new(
            Timestamp::new(59_000),
            Viewer::new(other_account()),
            vec![pr],
        )
        .unwrap(),
        truncated: false,
    }));
    assert_failure(&d, SyncFailure::GitHubFailing).await;
}

#[tokio::test]
async fn source_failures_preserve_the_last_success() {
    let reset = Timestamp::new(120_000);
    for (error, failure) in [
        (SourceError::Offline, SyncFailure::Offline),
        (
            SourceError::RateLimited { reset },
            SyncFailure::RateLimited(reset),
        ),
        (SourceError::Unavailable, SyncFailure::GitHubFailing),
    ] {
        let (d, _) = setup();
        d.pull_request_source.fetch.push(Err(error));
        assert_failure(&d, failure).await;
    }
}

#[tokio::test]
async fn token_failures_preserve_the_last_success() {
    let d = Doubles::default();
    d.clock.set(Timestamp::new(60_000));
    d.credential_store.load.push(Ok(Some(Credentials {
        refresh_token: None,
        expires_at: Some(Timestamp::new(1)),
        ..credentials()
    })));
    assert_failure(&d, SyncFailure::LoginExpired).await;
    assert!(d.pull_request_source.calls.get().is_empty());

    let (d, _) = setup();
    reject(&d, Err(RenewError::Offline));
    assert_failure(&d, SyncFailure::Offline).await;

    let (d, _) = setup();
    reject(&d, Ok(credentials()));
    d.pull_request_source
        .fetch
        .push(Err(SourceError::Unauthorized));
    assert_failure(&d, SyncFailure::LoginRevoked).await;
    assert_eq!(d.authentication.calls.get().len(), 1);
    assert_eq!(d.pull_request_source.calls.get().len(), 2);
}

#[tokio::test]
async fn failed_saves_leave_the_success_in_memory() {
    let (d, mut session) = setup();
    let result = fetched(vec![request(
        1,
        actor("bot", ActorKind::Bot),
        MergeState::Clean,
    )]);
    d.pull_request_source.fetch.push(Ok(result.clone()));
    d.snapshot_store
        .save
        .push(Err(StoreError::Failed("full".into())));
    d.settings_store
        .save
        .push(Err(StoreError::Failed("full".into())));
    assert_eq!(sync(&d.ports(), &mut session).await, SyncOutcome::Succeeded);
    assert_eq!(session.snapshot(), Some(&result.snapshot));
    assert_eq!(
        session.signed_in().unwrap().sync().last_success,
        Some(Timestamp::new(60_000))
    );
    assert_eq!(
        d.settings_store.calls.get(),
        [SettingsStoreCall::Save(Box::new(
            session.signed_in().unwrap().settings().clone()
        ))]
    );
    assert_eq!(success_phases(&d), [SyncPhase::FirstSync, SyncPhase::Idle]);
}

struct UnexpectedLanguages;

#[async_trait::async_trait]
impl crate::ports::SystemLanguages for UnexpectedLanguages {
    async fn preferred(&self) -> Vec<String> {
        panic!("unexpected language lookup")
    }
}

struct UnexpectedNetworkProbe;

#[async_trait::async_trait]
impl crate::ports::NetworkProbe for UnexpectedNetworkProbe {
    async fn has_route(&self) -> bool {
        panic!("unexpected network probe")
    }
}

fn unused_ports(d: &Doubles) -> Ports {
    Ports {
        system_languages: std::sync::Arc::new(UnexpectedLanguages),
        network_probe: std::sync::Arc::new(UnexpectedNetworkProbe),
        ..d.ports()
    }
}

fn assert_no_calls(d: &Doubles) {
    assert!(d.latest_version_source.calls.get().is_empty());
    assert!(d.update_store.calls.get().is_empty());
    assert!(d.authentication.calls.get().is_empty());
    assert!(d.browser.calls.get().is_empty());
    assert!(d.clock.calls.get().is_empty());
    assert!(d.login_item.calls.get().is_empty());
    assert!(d.panel_shortcut.calls.get().is_empty());
    assert!(d.credential_store.calls.get().is_empty());
    assert!(d.pull_request_source.calls.get().is_empty());
    assert!(d.screen_events.calls.get().is_empty());
    assert!(d.tray.calls.get().is_empty());
    assert!(d.snapshot_store.calls.get().is_empty());
    assert!(d.settings_store.calls.get().is_empty());
    assert!(d.notifier.calls.get().is_empty());
}

#[tokio::test]
async fn begin_without_an_account_uses_no_port() {
    let d = Doubles::default();
    let mut session = Session::new(crate::testing::english());
    assert_eq!(begin(&unused_ports(&d), &mut session).await, None);
    assert_eq!(session, Session::new(crate::testing::english()));
    assert_no_calls(&d);
}

#[tokio::test]
async fn finish_writes_the_recorded_failure_and_publishes_once() {
    let mut session = signed_in();
    let request = begin(&Doubles::default().ports(), &mut session)
        .await
        .unwrap();
    let d = Doubles::default();
    let response = SyncResponse {
        granted: None,
        result: Err(SyncFailure::GitHubFailing),
    };
    let expected = SyncOutcome::Failed(SyncFailure::GitHubFailing);
    let result = finish(&d.ports(), &mut session, request, response, |outcome, _| {
        assert_eq!(outcome, &expected);
        Some(SyncFailure::Offline)
    })
    .await;
    assert_eq!(result, Some(expected));
    assert_eq!(
        session.signed_in().unwrap().sync().failure,
        Some(SyncFailure::Offline)
    );
    assert_eq!(session.signed_in().unwrap().sync().phase, SyncPhase::Idle);
    assert!(matches!(d.screen_events.calls.get().as_slice(),
        [ScreenEventsCall::PanelChanged(panel)] if panel.sync == *session.signed_in().unwrap().sync()));
}

#[tokio::test]
async fn a_successful_finish_publishes_the_settings_once() {
    let mut session = signed_in();
    let request = begin(&Doubles::default().ports(), &mut session)
        .await
        .unwrap();
    let d = Doubles::default();
    let response = SyncResponse {
        granted: None,
        result: Ok(fetched(vec![])),
    };
    assert_eq!(
        finish(&d.ports(), &mut session, request, response, |_, _| None).await,
        Some(SyncOutcome::Succeeded)
    );
    assert!(matches!(d.screen_events.calls.get().as_slice(),
        [ScreenEventsCall::PanelChanged(_), ScreenEventsCall::SettingsChanged(state)] if Some(&state.settings) == session.signed_in().map(|s|s.settings())));
}

#[tokio::test]
async fn finish_discards_a_response_for_another_account() {
    let (d, mut session) = setup();
    let request = begin(&d.ports(), &mut session).await.unwrap();
    session.complete_login(
        Settings::default_for(other_account()),
        AccessScope::PrivateIncluded,
        None,
    );
    let before = session.clone();
    let response = SyncResponse {
        granted: Some(AccessScope::PublicOnly),
        result: Ok(fetched(vec![review(1, "kai")])),
    };
    let after_begin = Doubles::default();
    assert_eq!(
        finish(
            &unused_ports(&after_begin),
            &mut session,
            request,
            response,
            |_, _| panic!("stale response")
        )
        .await,
        None
    );
    assert_eq!(session, before);
    assert_no_calls(&after_begin);
}

#[tokio::test]
async fn finish_applies_to_the_session_as_it_is_now() {
    let (d, mut session) = setup();
    let first = review(1, "kai");
    previous(&mut session, vec![first.clone()]);
    let request = begin(&d.ports(), &mut session).await.unwrap();
    session.signed_in_mut().unwrap().settings_mut().mute(
        account().host().clone(),
        first.reference().repository().clone(),
    );
    let result = fetched(vec![first, review(2, "lee")]);
    d.pull_request_source.fetch.push(Ok(result.clone()));
    let response = fetch(&d.ports(), &request).await;
    assert_eq!(
        finish(&d.ports(), &mut session, request, response, |_, _| None).await,
        Some(SyncOutcome::Succeeded)
    );
    assert!(d.notifier.calls.get().is_empty());
    let tracked = session.signed_in().unwrap().tracked();
    assert_eq!(tracked.snapshot(), Some(&result.snapshot));
    assert_eq!(
        d.snapshot_store.calls.get(),
        [SnapshotStoreCall::Save(Box::new(tracked.clone()))]
    );
}

#[tokio::test]
async fn sends_a_merge_from_the_pull_request_source() {
    use grn_domain::{
        activity::Ownership,
        departure::{Departure, DepartureOutcome},
    };
    let (d, mut session) = setup();
    let pr = review(1, "ken");
    previous(&mut session, vec![pr.clone()]);
    let mut result = fetched(vec![]);
    result.departed.push(Departure::new(
        pr.reference().clone(),
        DepartureOutcome::Merged,
        Some(actor("sora", ActorKind::Human)),
    ));
    d.pull_request_source.fetch.push(Ok(result));
    assert_eq!(sync(&d.ports(), &mut session).await, SyncOutcome::Succeeded);
    let calls = d.notifier.calls.get();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0].0.content(),
        &NotificationContent::Merged {
            reference: pr.reference().clone(),
            title: pr.title().into(),
            by: Some(actor("sora", ActorKind::Human)),
            ownership: Ownership::Other(pr.author().clone())
        }
    );
}
