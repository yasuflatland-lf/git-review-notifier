use crate::{
    access_token::{renew_after_rejection, usable_token},
    build_display::publish,
    errors::SourceError,
    fetched::Fetched,
    locale::current_locale,
    ports::Ports,
    session::{Session, SyncFailure, SyncOutcome, SyncPhase},
    settings,
};
use grn_domain::{
    activity::{self, Evaluated, Previous},
    attention, grouping,
    identity::Account,
    merge_readiness::{self, MergeReadiness},
    notification::{self, Notification},
    pull_request::{PullRequestSnapshot, Snapshot},
    settings::{AccessScope, Settings},
    time::Timestamp,
    tracking::TrackedPullRequests,
};

/// What one sync takes out of the session before it fetches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyncRequest {
    account: Account,
    previous: Option<Snapshot>,
}

/// What the fetch step brings back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyncResponse {
    /// The scope read from the stored credentials, when they could be read.
    granted: Option<AccessScope>,
    result: Result<Fetched, SyncFailure>,
}

pub async fn begin(ports: &Ports, session: &mut Session) -> Option<SyncRequest> {
    let account = session.account.clone()?;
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

    Some(SyncRequest {
        account,
        previous: previous.cloned(),
    })
}

pub async fn fetch(ports: &Ports, request: &SyncRequest) -> SyncResponse {
    let mut granted = None;
    let result = fetch_snapshot(
        ports,
        &request.account,
        request.previous.as_ref(),
        &mut granted,
    )
    .await;
    SyncResponse { granted, result }
}

async fn fetch_snapshot(
    ports: &Ports,
    account: &Account,
    previous: Option<&Snapshot>,
    scope: &mut Option<AccessScope>,
) -> Result<Fetched, SyncFailure> {
    let source = &ports.pull_request_source;
    let usable = usable_token(ports, account).await?;
    *scope = Some(usable.scope);
    let result = match source.fetch(account, &usable.token, previous).await {
        Err(SourceError::Unauthorized) if !usable.renewed => {
            let (renewed, granted) = renew_after_rejection(ports, account).await?;
            *scope = Some(granted);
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

pub async fn finish(
    ports: &Ports,
    session: &mut Session,
    request: SyncRequest,
    response: SyncResponse,
    record: impl FnOnce(&SyncOutcome, Timestamp) -> Option<SyncFailure> + Send,
) -> Option<SyncOutcome> {
    let account = request.account;
    if session.account.as_ref() != Some(&account) {
        return None;
    }
    if let Some(granted) = response.granted {
        session.scope = granted;
    }
    let outcome = match response.result {
        Ok(fetched) if fetched.snapshot.viewer().account() != &account => {
            SyncOutcome::Failed(SyncFailure::GitHubFailing)
        }
        Ok(fetched) => {
            apply(ports, session, account, fetched).await;
            SyncOutcome::Succeeded
        }
        Err(failure) => SyncOutcome::Failed(failure),
    };
    session.sync.failure = record(&outcome, ports.clock.now());
    session.sync.phase = SyncPhase::Idle;
    publish(ports, session).await;
    if outcome == SyncOutcome::Succeeded {
        settings::publish(ports, session).await;
    }
    Some(outcome)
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
    let added_bot = settings.record_bots(&snapshot);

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
        .record_sync(snapshot, readiness, activity.into_event_times())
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
        activity.events(),
        activity.summary(),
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

#[cfg(test)]
mod tests;
