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
use pr_nudger_domain::{
    activity::{self, Previous},
    error::ValueError,
    grouping,
    identity::Account,
    language::ShippedLocales,
    notification::{self, Notification},
    pull_request::Snapshot,
    settings::{AccessScope, Settings},
    time::Timestamp,
};
#[cfg(test)]
use pr_nudger_domain::{merge_readiness::MergeReadiness, pull_request::PullRequestSnapshot};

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
        Ok(fetched) => match apply(ports, signed_in, &shipped, fetched).await {
            Ok(()) => SyncOutcome::Succeeded,
            Err(_) => SyncOutcome::Failed(SyncFailure::GitHubFailing),
        },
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
) -> Result<(), ValueError> {
    let now = ports.clock.now();
    let snapshot = fetched.snapshot;
    let settings = signed_in.settings();
    let tracked = signed_in.tracked();
    let current = tracked.evaluate_fetched(
        &snapshot,
        settings.known_bots(),
        settings.muted_repositories(),
    )?;
    let added_bot = signed_in.settings_mut().record_bots(&snapshot);

    let settings = signed_in.settings();
    let tracked = signed_in.tracked();
    let previous_snapshot = tracked.snapshot();
    let previous = tracked.evaluate_stored(settings.known_bots(), settings.muted_repositories());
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
        .record_sync(snapshot, readiness, activity.into_event_times())?;
    signed_in.set_truncated(fetched.truncated);
    if let Err(error) = ports.snapshot_store.save(signed_in.tracked()).await {
        tracing::warn!(%error, "Could not save tracked pull requests");
    }
    if added_bot && let Err(error) = ports.settings_store.save(signed_in.settings()).await {
        tracing::warn!(%error, "Could not save settings");
    }
    signed_in.sync_mut().last_success = Some(now);
    Ok(())
}

fn batch_notifications(
    snapshot: &Snapshot,
    settings: &Settings,
    activity: &activity::Derivation,
) -> Vec<Notification> {
    notification::batch(
        activity.events(),
        activity.summary(),
        settings.muted_repositories(),
        &grouping::group_keys(settings.patterns(), snapshot),
    )
}

#[cfg(test)]
mod tests;
