use crate::{ports::Ports, session::Session};
use pr_nudger_domain::language::{LanguagePreference, Locale, ShippedLocales};

pub async fn current_locale(ports: &Ports, session: &Session) -> Locale {
    let preference = session
        .signed_in()
        .map_or(&LanguagePreference::MatchSystem, |s| {
            s.settings().language()
        });
    resolve_locale(ports, preference, session.shipped_locales()).await
}

pub(crate) async fn resolve_locale(
    ports: &Ports,
    preference: &LanguagePreference,
    shipped: &ShippedLocales,
) -> Locale {
    preference.resolve(&ports.system_languages.preferred().await, shipped)
}
