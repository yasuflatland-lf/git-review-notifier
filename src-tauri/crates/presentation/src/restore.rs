use grn_application::{
    errors::StoreError,
    ports::Ports,
    session::{Session, SignedIn},
};
use grn_domain::{
    language::ShippedLocales,
    settings::{AccessScope, Settings},
};

fn loaded<T>(item: &str, result: Result<Option<T>, StoreError>) -> Option<T> {
    result.unwrap_or_else(|error| {
        tracing::warn!(%error, item, "Could not restore saved data");
        None
    })
}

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

#[cfg(test)]
mod tests;
