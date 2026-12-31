use crate::{
    access_token::{renew_after_rejection, usable_token},
    build_display::publish,
    errors::SourceError,
    fetched::Fetched,
    locale::resolve_locale,
    ports::Ports,
    session::{Session, SignedIn, SyncFailure, SyncOutcome, SyncPhase},
    settings,
};
use grn_domain::{
    activity::{self, Evaluated, Previous},
    attention, grouping,
    identity::Account,
    language::ShippedLocales,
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
    let previous = session.snapshot().cloned();
    let signed_in = session.signed_in_mut()?;
    let account = signed_in.account().clone();
    signed_in.sync_mut().phase = if previous.is_some() {
        SyncPhase::Syncing
    } else {
        SyncPhase::FirstSync
    };
    publish(ports, session).await;

    Some(SyncRequest { account, previous })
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
    let shipped = session.shipped_locales().clone();
    let signed_in = session.signed_in_mut()?;
    if signed_in.account() != &account {
        return None;
    }
    if let Some(granted) = response.granted {
        signed_in.set_scope(granted);
    }
    let outcome = match response.result {
        Ok(fetched) if fetched.snapshot.viewer().account() != &account => {
            SyncOutcome::Failed(SyncFailure::GitHubFailing)
        }
        Ok(fetched) => {
            apply(ports, signed_in, &shipped, fetched).await;
            SyncOutcome::Succeeded
        }
        Err(failure) => SyncOutcome::Failed(failure),
    };
    signed_in.sync_mut().failure = record(&outcome, ports.clock.now());
    signed_in.sync_mut().phase = SyncPhase::Idle;
    publish(ports, session).await;
    if outcome == SyncOutcome::Succeeded {
        settings::publish(ports, session).await;
    }
    Some(outcome)
}

async fn apply(
    ports: &Ports,
    signed_in: &mut SignedIn,
    shipped: &ShippedLocales,
    fetched: Fetched,
) {
    let now = ports.clock.now();
    let snapshot = fetched.snapshot;
    let settings = signed_in.settings();
    let tracked = signed_in.tracked();
    let current: Vec<_> = snapshot
        .pull_requests()
        .iter()
        .map(|(reference, pr)| {
            let readiness = merge_readiness::evaluate(
                pr.merge_inputs(),
                pr.draft(),
                tracked.readiness().get(reference),
            );
            classify(pr, &snapshot, settings, readiness)
        })
        .collect();
    let added_bot = signed_in.settings_mut().record_bots(&snapshot);

    let settings = signed_in.settings();
    let tracked = signed_in.tracked();
    let previous_snapshot = tracked.snapshot();
    let previous = previous_snapshot
        .map(|snapshot| classify_previous(tracked, snapshot, settings))
        .unwrap_or_default();
    let activity = activity::derive(
        previous_snapshot.map(|snapshot| Previous {
            items: &previous,
            fetched_at: snapshot.fetched_at(),
        }),
        &current,
        &fetched.departed,
        snapshot.viewer(),
        settings.known_bots(),
        settings.muted_repositories(),
        now,
    );
    let notifications = batch_notifications(&snapshot, settings, &activity);
    if !notifications.is_empty() {
        let locale = resolve_locale(ports, settings.language(), shipped).await;
        for notification in notifications {
            ports.notifier.send(&notification, &locale).await;
        }
    }

    let readiness = current
        .into_iter()
        .map(|item| (item.pull_request.reference().clone(), item.readiness))
        .collect();
    signed_in
        .tracked_mut()
        .record_sync(snapshot, readiness, activity.into_event_times())
        .expect("snapshot and tracking both match the session account");
    signed_in.set_truncated(fetched.truncated);
    if let Err(error) = ports.snapshot_store.save(signed_in.tracked()).await {
        tracing::warn!(%error, "Could not save tracked pull requests");
    }
    if added_bot && let Err(error) = ports.settings_store.save(signed_in.settings()).await {
        tracing::warn!(%error, "Could not save settings");
    }
    signed_in.sync_mut().last_success = Some(now);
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
