use crate::{
    build_display, errors::UpdateCheckError, locale::current_locale, ports::Ports, session::Session,
};
use grn_domain::{
    notification::Notification,
    update::{self, AppVersion},
};

/// Run the request without holding the session lock.
pub async fn check(ports: &Ports) -> Result<AppVersion, UpdateCheckError> {
    ports
        .latest_version_source
        .latest()
        .await
        .inspect_err(|error| eprintln!("check for an update: {error}"))
}

pub async fn record(ports: &Ports, session: &mut Session, latest: AppVersion) {
    session.set_update(session.update().clone().with_latest(latest));
    save(ports, session).await;
    build_display::publish(ports, session).await;
    announce(ports, session).await;
}

pub async fn announce(ports: &Ports, session: &mut Session) {
    let Some(running) = session.running_version() else {
        return;
    };
    let Some(version) =
        update::to_announce(running, session.update(), session.signed_in().is_some()).cloned()
    else {
        return;
    };
    let notification = Notification::update_available(version.clone());
    let locale = current_locale(ports, session).await;
    ports.notifier.send(&notification, &locale).await;
    session.set_update(session.update().clone().with_announced(version));
    save(ports, session).await;
}

async fn save(ports: &Ports, session: &Session) {
    if let Err(error) = ports.update_store.save(session.update()).await {
        eprintln!("save update state: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        errors::StoreError,
        testing::{self, Doubles, ScreenEventsCall::PanelChanged, UpdateStoreCall::Save},
    };
    use grn_domain::{
        language::{LanguagePreference, Locale, ShippedLocales},
        update::UpdateState,
    };

    fn version(text: &str) -> AppVersion {
        AppVersion::parse(text).unwrap()
    }

    fn state(latest: &str, announced: Option<&str>) -> UpdateState {
        UpdateState::new(Some(version(latest)), announced.map(version))
    }

    fn setup() -> (Doubles, Session, Locale) {
        let locales = ShippedLocales::new(vec!["en".into(), "ja".into()]).unwrap();
        let locale = Locale::new("ja", &locales).unwrap();
        let mut session = testing::signed_in_with_locales(locales);
        session.set_running_version(Some(version("0.2.0")));
        session
            .signed_in_mut()
            .unwrap()
            .settings_mut()
            .set_language(LanguagePreference::Explicit(locale.clone()));
        (Doubles::default(), session, locale)
    }

    fn notice(text: &str, locale: &Locale) -> (Notification, Locale) {
        (
            Notification::update_available(version(text)),
            locale.clone(),
        )
    }

    async fn run_check(d: &Doubles, session: &mut Session, text: &str) {
        let ports = d.ports();
        d.latest_version_source.latest.push(Ok(version(text)));
        let latest = check(&ports).await.unwrap();
        record(&ports, session, latest).await;
        assert!(d.pull_request_source.calls.get().is_empty());
    }

    #[tokio::test]
    async fn each_new_version_is_announced_once_in_the_viewers_language() {
        let (d, mut session, locale) = setup();
        run_check(&d, &mut session, "0.3.0").await;
        let first = state("0.3.0", Some("0.3.0"));
        assert_eq!(session.update(), &first);
        assert_eq!(
            d.update_store.calls.get(),
            [Save(state("0.3.0", None)), Save(first.clone())]
        );
        assert_eq!(d.notifier.calls.get(), [notice("0.3.0", &locale)]);
        assert!(matches!(d.screen_events.calls.get().as_slice(),
            [PanelChanged(panel)] if panel.update == Some(version("0.3.0"))));

        run_check(&d, &mut session, "0.3.0").await;
        assert_eq!(d.notifier.calls.get(), [notice("0.3.0", &locale)]);

        run_check(&d, &mut session, "0.3.1").await;
        assert_eq!(
            d.notifier.calls.get(),
            [notice("0.3.0", &locale), notice("0.3.1", &locale)]
        );
        assert_eq!(
            d.update_store.calls.get(),
            [
                Save(state("0.3.0", None)),
                Save(first.clone()),
                Save(first),
                Save(state("0.3.1", Some("0.3.0"))),
                Save(state("0.3.1", Some("0.3.1"))),
            ]
        );
        assert_eq!(d.latest_version_source.calls.get().len(), 3);
        assert_eq!(d.screen_events.calls.get().len(), 3);
    }

    #[tokio::test]
    async fn a_check_while_logged_out_defers_the_notice_until_login() {
        let (d, mut session, locale) = setup();
        let account = session.signed_in().unwrap().clone();
        session.log_out();
        run_check(&d, &mut session, "0.3.0").await;
        assert_eq!(d.update_store.calls.get(), [Save(state("0.3.0", None))]);
        assert!(d.notifier.calls.get().is_empty());
        assert_eq!(
            d.screen_events.calls.get(),
            [PanelChanged(testing::panel(&session))]
        );

        session.complete_login(account.settings().clone(), account.scope(), None);
        announce(&d.ports(), &mut session).await;
        assert_eq!(d.notifier.calls.get(), [notice("0.3.0", &locale)]);
        assert_eq!(
            d.update_store.calls.get(),
            [
                Save(state("0.3.0", None)),
                Save(state("0.3.0", Some("0.3.0")))
            ]
        );
        assert_eq!(d.screen_events.calls.get().len(), 1);
        assert_eq!(d.latest_version_source.calls.get().len(), 1);
        assert!(d.pull_request_source.calls.get().is_empty());
    }

    #[tokio::test]
    async fn the_running_version_leaves_no_banner_even_after_a_higher_version() {
        for previous in [None, Some(version("0.3.0"))] {
            let (d, mut session, _) = setup();
            session.set_update(UpdateState::new(previous.clone(), None));
            assert_eq!(session.available_update(), previous.as_ref());
            run_check(&d, &mut session, "0.2.0").await;
            assert_eq!(session.available_update(), None);
            assert_eq!(d.update_store.calls.get(), [Save(state("0.2.0", None))]);
            assert!(d.notifier.calls.get().is_empty());
            assert!(matches!(d.screen_events.calls.get().as_slice(),
                [PanelChanged(panel)] if panel.update.is_none()));
        }
    }

    #[tokio::test]
    async fn a_failed_request_leaves_the_session_and_display_alone() {
        let (d, mut session, _) = setup();
        session.set_update(state("0.3.0", None));
        let before = session.clone();
        d.latest_version_source
            .latest
            .push(Err(UpdateCheckError::Offline));
        assert_eq!(check(&d.ports()).await, Err(UpdateCheckError::Offline));
        assert_eq!(d.latest_version_source.calls.get(), [()]);
        assert_eq!(session, before);
        assert!(d.update_store.calls.get().is_empty());
        assert!(d.notifier.calls.get().is_empty());
        assert!(d.screen_events.calls.get().is_empty());
        assert!(d.tray.calls.get().is_empty());
        assert!(d.pull_request_source.calls.get().is_empty());
    }

    #[tokio::test]
    async fn failed_saves_do_not_prevent_or_repeat_the_notice() {
        let (d, mut session, locale) = setup();
        for _ in 0..2 {
            d.update_store
                .save
                .push(Err(StoreError::Failed("disk full".into())));
        }
        run_check(&d, &mut session, "0.3.0").await;
        assert_eq!(session.update(), &state("0.3.0", Some("0.3.0")));
        assert_eq!(d.notifier.calls.get(), [notice("0.3.0", &locale)]);
        announce(&d.ports(), &mut session).await;
        assert_eq!(d.notifier.calls.get().len(), 1);
        assert_eq!(
            d.update_store.calls.get(),
            [
                Save(state("0.3.0", None)),
                Save(state("0.3.0", Some("0.3.0")))
            ]
        );
        assert_eq!(d.screen_events.calls.get().len(), 1);
        assert!(d.pull_request_source.calls.get().is_empty());
    }

    #[tokio::test]
    async fn no_running_version_means_no_announcement() {
        let d = Doubles::default();
        let mut session = testing::signed_in();
        session.set_update(state("0.3.0", None));
        announce(&d.ports(), &mut session).await;
        assert_eq!(session.update(), &state("0.3.0", None));
        assert!(d.notifier.calls.get().is_empty());
        assert!(d.update_store.calls.get().is_empty());
        assert!(d.screen_events.calls.get().is_empty());
        assert!(d.pull_request_source.calls.get().is_empty());
    }
}
