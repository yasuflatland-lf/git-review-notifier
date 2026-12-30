use crate::{
    access_token::{renew_after_rejection, usable_token},
    build_display::{current_locale, publish},
    errors::SourceError,
    fetched::Fetched,
    ports::Ports,
    session::{Session, SyncFailure, SyncOutcome, SyncPhase},
};
use grn_domain::{
    activity::{self, Evaluated, Previous},
    attention, grouping,
    identity::{Account, ActorKind},
    merge_readiness::{self, MergeReadiness},
    notification::{self, Notification},
    pull_request::{PullRequestSnapshot, Snapshot},
    settings::{AccessScope, Settings},
    tracking::TrackedPullRequests,
};

pub async fn sync(ports: &Ports, session: &mut Session) -> SyncOutcome {
    let Some(account) = session.account.clone() else {
        return SyncOutcome::Failed(SyncFailure::LoginRevoked);
    };
    if session
        .tracked
        .as_ref()
        .is_some_and(|tracked| tracked.account() != &account)
    {
        session.tracked = None;
    }
    let previous = session
        .tracked
        .as_ref()
        .and_then(TrackedPullRequests::snapshot);
    session.sync.phase = if previous.is_some() {
        SyncPhase::Syncing
    } else {
        SyncPhase::FirstSync
    };
    publish(ports, session).await;

    let outcome = match fetch(ports, &account, previous, &mut session.scope).await {
        Ok(fetched) if fetched.snapshot.viewer().account() != &account => {
            SyncOutcome::Failed(SyncFailure::GitHubFailing)
        }
        Ok(fetched) => {
            apply(ports, session, account, fetched).await;
            SyncOutcome::Succeeded
        }
        Err(failure) => SyncOutcome::Failed(failure),
    };
    session.sync.phase = SyncPhase::Idle;
    publish(ports, session).await;
    outcome
}

async fn fetch(
    ports: &Ports,
    account: &Account,
    previous: Option<&Snapshot>,
    scope: &mut AccessScope,
) -> Result<Fetched, SyncFailure> {
    let source = &ports.pull_request_source;
    let usable = usable_token(ports, account).await?;
    *scope = usable.scope;
    let result = match source.fetch(account, &usable.token, previous).await {
        Err(SourceError::Unauthorized) if !usable.renewed => {
            let (renewed, granted) = renew_after_rejection(ports, account).await?;
            *scope = granted;
            source.fetch(account, &renewed, previous).await
        }
        result => result,
    };
    result.map_err(|error| match error {
        SourceError::Offline => SyncFailure::Offline,
        SourceError::RateLimited { reset } => SyncFailure::RateLimited(reset),
        SourceError::Unavailable => SyncFailure::GitHubFailing,
        SourceError::Unauthorized => SyncFailure::LoginRevoked,
    })
}

async fn apply(ports: &Ports, session: &mut Session, account: Account, fetched: Fetched) {
    let now = ports.clock.now();
    let snapshot = fetched.snapshot;
    let mut defaults = Settings::default_for(account.clone());
    let settings = session.settings.as_mut().unwrap_or(&mut defaults);
    let tracked = session.tracked.as_ref();
    let current: Vec<_> = snapshot
        .pull_requests()
        .iter()
        .map(|(reference, pr)| {
            let readiness = merge_readiness::evaluate(
                pr.merge_inputs(),
                pr.draft(),
                tracked.and_then(|tracked| tracked.readiness().get(reference)),
            );
            classify(pr, &snapshot, settings, readiness)
        })
        .collect();
    let added_bot = record_bots(&snapshot, settings);

    let previous_snapshot = tracked.and_then(TrackedPullRequests::snapshot);
    let previous = tracked
        .zip(previous_snapshot)
        .map(|(tracked, snapshot)| classify_previous(tracked, snapshot, settings))
        .unwrap_or_default();
    let activity = activity::derive(
        previous_snapshot.map(|snapshot| Previous {
            items: &previous,
            fetched_at: snapshot.fetched_at(),
        }),
        &current,
        snapshot.viewer(),
        settings.known_bots(),
        settings.muted_repositories(),
        now,
    );
    let notifications = batch_notifications(&snapshot, settings, &activity);
    if !notifications.is_empty() {
        let locale = current_locale(ports, session).await;
        for notification in notifications {
            ports.notifier.send(&notification, &locale).await;
        }
    }

    let tracked = session
        .tracked
        .get_or_insert_with(|| TrackedPullRequests::new(account));
    let readiness = current
        .into_iter()
        .map(|item| (item.pull_request.reference().clone(), item.readiness))
        .collect();
    tracked
        .record_sync(snapshot, readiness, activity.event_times)
        .expect("snapshot and tracking both match the session account");
    session.truncated = fetched.truncated;
    if let Err(error) = ports.snapshot_store.save(tracked).await {
        eprintln!("save tracked pull requests: {error}");
    }
    if added_bot
        && let Some(settings) = &session.settings
        && let Err(error) = ports.settings_store.save(settings).await
    {
        eprintln!("save settings: {error}");
    }
    session.sync.last_success = Some(now);
    session.sync.failure = None;
}

fn batch_notifications(
    snapshot: &Snapshot,
    settings: &Settings,
    activity: &activity::Derivation,
) -> Vec<Notification> {
    let groups = snapshot
        .pull_requests()
        .iter()
        .filter_map(|(reference, pr)| {
            grouping::apply_patterns(settings.patterns(), pr.title())
                .map(|matched| (reference.clone(), matched.key))
        })
        .collect();
    notification::batch(
        &activity.events,
        activity.summary.as_ref(),
        settings.muted_repositories(),
        &groups,
    )
}

fn classify_previous<'a>(
    tracked: &TrackedPullRequests,
    snapshot: &'a Snapshot,
    settings: &Settings,
) -> Vec<Evaluated<'a>> {
    snapshot
        .pull_requests()
        .iter()
        .filter_map(|(reference, pr)| {
            let readiness = tracked.readiness().get(reference)?;
            Some(classify(pr, snapshot, settings, readiness.clone()))
        })
        .collect()
}

fn classify<'a>(
    pr: &'a PullRequestSnapshot,
    snapshot: &Snapshot,
    settings: &Settings,
    readiness: MergeReadiness,
) -> Evaluated<'a> {
    let attention = attention::classify(
        pr,
        snapshot.viewer(),
        settings.known_bots(),
        settings.muted_repositories(),
        &readiness,
    );
    Evaluated {
        pull_request: pr,
        attention,
        readiness,
    }
}

fn record_bots(snapshot: &Snapshot, settings: &mut Settings) -> bool {
    let before = settings.known_bots().bots().len();
    for pr in snapshot.pull_requests().values() {
        let actors = std::iter::once(pr.author())
            .chain(pr.opinions().iter().map(|review| review.reviewer()))
            .chain(
                pr.unresolved_thread_comments()
                    .iter()
                    .chain(pr.top_level_comments())
                    .map(|comment| comment.author()),
            );
        for actor in actors.filter(|actor| actor.kind() == ActorKind::Bot) {
            settings.record_bot(actor.login().clone());
        }
    }
    settings.known_bots().bots().len() > before
}

#[cfg(test)]
mod tests;
