use crate::{
    build_display,
    errors::StoreError,
    ports::Ports,
    session::{Session, SignedIn},
    settings,
};
use pr_nudger_domain::{
    language::ShippedLocales,
    settings::{AccessScope, Settings},
};

fn loaded<T>(item: &str, result: Result<Option<T>, StoreError>) -> Option<T> {
    result.unwrap_or_else(|error| {
        tracing::warn!(%error, item, "Could not restore saved data");
        None
    })
}

/// Builds the session from the stores. The flag says whether saved settings were found.
pub async fn restore(ports: &Ports, shipped_locales: ShippedLocales) -> (Session, bool) {
    let (mut session, saved) = restore_account(ports, shipped_locales).await;
    if let Some(update) = loaded("update", ports.update_store.load().await) {
        session.set_update(update);
    }
    (session, saved)
}

async fn restore_account(ports: &Ports, shipped_locales: ShippedLocales) -> (Session, bool) {
    let Some(account) = loaded("account", ports.settings_store.load_current_account().await) else {
        return (Session::new(shipped_locales), false);
    };
    let settings = loaded("settings", ports.settings_store.load(&account).await);
    let saved = settings.is_some();
    let tracked = loaded("snapshot", ports.snapshot_store.load(&account).await);
    let scope = loaded("credentials", ports.credential_store.load(&account).await)
        .map_or(AccessScope::PrivateIncluded, |credentials| {
            credentials.scope
        });
    let settings = settings.unwrap_or_else(|| Settings::default_for(account));
    let mut signed_in = SignedIn::new(settings, tracked, scope, None);
    signed_in.sync_mut().last_success = signed_in
        .tracked()
        .snapshot()
        .map(|snapshot| snapshot.fetched_at());
    (Session::restored(shipped_locales, signed_in), saved)
}

/// Applies saved settings to the OS when `saved` is true, then publishes the first display.
pub async fn show_restored(ports: &Ports, session: &Session, saved: bool) {
    if saved && let Some(signed_in) = session.signed_in() {
        settings::apply_to_system(ports, signed_in.settings()).await;
    }
    build_display::publish(ports, session).await;
}

#[cfg(test)]
mod tests;
