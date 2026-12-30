use crate::{
    build_display,
    errors::{ShortcutError, SystemError},
    locale::current_locale,
    ports::Ports,
    session::Session,
    view_state::SettingsState,
};
use grn_domain::{
    identity::Login,
    settings::{Settings, Shortcut},
};

pub async fn settings_state(ports: &Ports, session: &Session) -> Option<SettingsState> {
    let signed_in = session.signed_in()?;
    Some(SettingsState {
        account: signed_in.account().clone(),
        settings: signed_in.settings().clone(),
        locale: current_locale(ports, session).await,
        scope: signed_in.scope(),
        shipped_locales: session.shipped_locales().clone(),
    })
}

/// Applies the change, saves the settings and publishes the panel and the tray.
pub(crate) async fn change_panel_settings(
    ports: &Ports,
    session: &mut Session,
    change: impl FnOnce(&mut Settings),
) {
    if let Some(signed_in) = session.signed_in_mut() {
        let settings = signed_in.settings_mut();
        change(settings);
        if let Err(error) = ports.settings_store.save(settings).await {
            eprintln!("Failed to save settings: {error}");
        }
    }
    build_display::publish(ports, session).await;
}

/// `change_panel_settings`, then publishes the settings state to the settings window.
pub(crate) async fn change_settings(
    ports: &Ports,
    session: &mut Session,
    change: impl FnOnce(&mut Settings),
) {
    change_panel_settings(ports, session, change).await;
    publish(ports, session).await;
}

/// Applies launch at login and the panel shortcut to the OS. A failure is logged.
pub async fn apply_to_system(ports: &Ports, settings: &Settings) {
    if let Err(error) = ports
        .login_item
        .set_enabled(settings.launch_at_login())
        .await
    {
        eprintln!("Could not apply launch at login: {error}");
    }
    if let Err(error) = ports.panel_shortcut.register(settings.shortcut()).await {
        eprintln!("Could not apply panel shortcut: {error}");
    }
}

/// Sends the settings state to the settings window when the session has an account.
pub async fn publish(ports: &Ports, session: &Session) {
    if let Some(state) = settings_state(ports, session).await {
        ports.screen_events.settings_changed(&state).await;
    }
}

pub async fn set_bot_trusted(ports: &Ports, session: &mut Session, login: Login, trusted: bool) {
    change_settings(ports, session, |settings| {
        settings.set_bot_treatment(&login, trusted);
    })
    .await;
}

pub async fn set_launch_at_login(
    ports: &Ports,
    session: &mut Session,
    enabled: bool,
) -> Result<(), SystemError> {
    ports.login_item.set_enabled(enabled).await?;
    change_settings(ports, session, |settings| {
        settings.set_launch_at_login(enabled)
    })
    .await;
    Ok(())
}

pub async fn set_shortcut(
    ports: &Ports,
    session: &mut Session,
    shortcut: Option<Shortcut>,
) -> Result<(), ShortcutError> {
    ports.panel_shortcut.register(shortcut.as_ref()).await?;
    change_settings(ports, session, |settings| match shortcut {
        Some(shortcut) => settings.set_shortcut(shortcut),
        None => settings.clear_shortcut(),
    })
    .await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        errors::StoreError,
        testing::{Doubles, ScreenEventsCall, SettingsStoreCall, signed_in},
    };
    use grn_domain::{
        language::ShippedLocales,
        settings::{AccessScope, Modifier},
    };

    #[tokio::test]
    async fn state_requires_an_account_and_settings_and_resolves_system_language() {
        let doubles = Doubles::default();
        let ports = doubles.ports();
        doubles.system_languages.set(vec!["ja-JP".into()]);
        let mut session = crate::testing::signed_in_with_locales(
            ShippedLocales::new(vec!["en".into(), "ja".into()]).unwrap(),
        );
        session
            .signed_in_mut()
            .unwrap()
            .set_scope(AccessScope::PublicOnly);
        let state = settings_state(&ports, &session).await.unwrap();
        assert_eq!(state.locale.tag(), "ja");
        assert_eq!(state.scope, session.signed_in().unwrap().scope());
        assert_eq!(&state.shipped_locales, session.shipped_locales());
        session.log_out();
        assert_eq!(settings_state(&ports, &session).await, None);
    }

    #[tokio::test]
    async fn only_known_bots_can_be_trusted() {
        let doubles = Doubles::default();
        let ports = doubles.ports();
        let mut session = signed_in();
        let login = Login::new("kai").unwrap();
        let before = session.clone();
        set_bot_trusted(&ports, &mut session, login.clone(), true).await;
        assert_eq!(session, before);
        session
            .signed_in_mut()
            .unwrap()
            .settings_mut()
            .record_bot(login.clone());
        set_bot_trusted(&ports, &mut session, login.clone(), true).await;
        assert!(session.signed_in().unwrap().settings().known_bots().bots()[&login]);

        set_bot_trusted(&ports, &mut session, login.clone(), false).await;
        let settings = session.signed_in().unwrap().settings().clone();
        assert!(!settings.known_bots().bots()[&login]);
        assert_eq!(
            doubles.settings_store.calls.get().last(),
            Some(&SettingsStoreCall::Save(Box::new(settings.clone())))
        );
        assert!(matches!(
            doubles.screen_events.calls.get().last(),
            Some(ScreenEventsCall::SettingsChanged(state)) if state.settings == settings
        ));
    }

    #[tokio::test]
    async fn launch_at_login_is_saved_only_after_success() {
        let doubles = Doubles::default();
        let ports = doubles.ports();
        let mut session = signed_in();
        let error = SystemError::Failed("unavailable".into());
        doubles.login_item.set_enabled.push(Err(error.clone()));
        assert_eq!(
            set_launch_at_login(&ports, &mut session, false).await,
            Err(error)
        );
        assert!(session.signed_in().unwrap().settings().launch_at_login());
        assert!(doubles.screen_events.calls.get().is_empty());
        set_launch_at_login(&ports, &mut session, false)
            .await
            .unwrap();
        assert_eq!(doubles.login_item.calls.get(), [false, false]);
        let settings = session.signed_in().unwrap().settings().clone();
        assert!(!settings.launch_at_login());
        assert_eq!(
            doubles.settings_store.calls.get(),
            [SettingsStoreCall::Save(Box::new(settings))]
        );
    }

    #[tokio::test]
    async fn shortcut_clash_preserves_the_registered_shortcut_until_cleared() {
        let doubles = Doubles::default();
        let ports = doubles.ports();
        let mut session = signed_in();
        let shortcut = |key: &str| Some(Shortcut::new(vec![Modifier::Alt], key.into()).unwrap());
        set_shortcut(&ports, &mut session, shortcut("P"))
            .await
            .unwrap();
        assert_eq!(
            session.signed_in().unwrap().settings().shortcut(),
            shortcut("P").as_ref()
        );
        let before = session.clone();
        doubles
            .panel_shortcut
            .register
            .push(Err(ShortcutError::Clash));
        assert_eq!(
            set_shortcut(&ports, &mut session, shortcut("Q")).await,
            Err(ShortcutError::Clash)
        );
        assert_eq!(session, before);
        set_shortcut(&ports, &mut session, None).await.unwrap();
        assert!(session.signed_in().unwrap().settings().shortcut().is_none());
        assert_eq!(
            doubles.panel_shortcut.calls.get(),
            [shortcut("P"), shortcut("Q"), None]
        );
        assert_eq!(doubles.settings_store.calls.get().len(), 2);
        assert_eq!(doubles.screen_events.calls.get().len(), 4);
    }

    #[tokio::test]
    async fn failed_save_still_publishes_the_running_settings() {
        let doubles = Doubles::default();
        doubles
            .settings_store
            .save
            .push(Err(StoreError::Failed("full".into())));
        let mut session = signed_in();
        set_launch_at_login(&doubles.ports(), &mut session, false)
            .await
            .unwrap();
        assert!(matches!(
            doubles.screen_events.calls.get().as_slice(),
            [ScreenEventsCall::PanelChanged(_), ScreenEventsCall::SettingsChanged(state)]
                if !state.settings.launch_at_login()
        ));
        assert_eq!(doubles.tray.calls.get().len(), 1);
    }

    #[tokio::test]
    async fn logged_out_changes_still_call_the_system_and_publish_the_display() {
        let doubles = Doubles::default();
        let ports = doubles.ports();
        let mut session = crate::testing::logged_out();
        set_launch_at_login(&ports, &mut session, false)
            .await
            .unwrap();
        set_shortcut(&ports, &mut session, None).await.unwrap();
        assert_eq!(doubles.login_item.calls.get(), [false]);
        assert_eq!(doubles.panel_shortcut.calls.get(), [None]);
        assert!(doubles.settings_store.calls.get().is_empty());
        assert!(matches!(
            doubles.screen_events.calls.get().as_slice(),
            [
                ScreenEventsCall::PanelChanged(_),
                ScreenEventsCall::PanelChanged(_)
            ]
        ));
        assert_eq!(doubles.tray.calls.get().len(), 2);
    }
}
