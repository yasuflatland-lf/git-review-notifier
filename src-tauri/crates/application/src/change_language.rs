use crate::{ports::Ports, session::Session, settings::change_settings};
use pr_nudger_domain::language::LanguagePreference;

pub async fn set_language(ports: &Ports, session: &mut Session, preference: LanguagePreference) {
    change_settings(ports, session, |settings| settings.set_language(preference)).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Doubles, ScreenEventsCall, SettingsStoreCall};
    use pr_nudger_domain::language::{Locale, ShippedLocales};

    #[tokio::test]
    async fn language_is_saved_and_applied_to_both_screens_and_the_tray() {
        let doubles = Doubles::default();
        let mut session = crate::testing::signed_in_with_locales(
            ShippedLocales::new(vec!["en".into(), "ja".into()]).unwrap(),
        );
        let ja = Locale::new("ja", session.shipped_locales()).unwrap();
        let preference = LanguagePreference::Explicit(ja.clone());
        set_language(&doubles.ports(), &mut session, preference.clone()).await;
        let settings = session.signed_in().unwrap().settings().clone();
        assert_eq!(settings.language(), &preference);
        assert!(matches!(doubles.screen_events.calls.get().as_slice(),
            [ScreenEventsCall::PanelChanged(panel), ScreenEventsCall::SettingsChanged(state)]
            if panel.locale == ja && state.locale == ja && state.settings == settings));
        assert_eq!(doubles.tray.calls.get()[0].1, ja);
        assert_eq!(
            doubles.settings_store.calls.get(),
            [SettingsStoreCall::Save(Box::new(settings))]
        );
    }
}
