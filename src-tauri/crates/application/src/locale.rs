use crate::{ports::Ports, session::Session};
use grn_domain::{
    language::{LanguagePreference, Locale},
    settings::Settings,
};

pub async fn current_locale(ports: &Ports, session: &Session) -> Locale {
    let preference = session
        .settings
        .as_ref()
        .map_or(&LanguagePreference::MatchSystem, Settings::language);
    preference.resolve(
        &ports.system_languages.preferred().await,
        &session.shipped_locales,
    )
}
