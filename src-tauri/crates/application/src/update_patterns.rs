use crate::{build_display, errors::StoreError, ports::Ports, session::Session, settings};
pub use pr_nudger_domain::grouping::PatternError;
use pr_nudger_domain::grouping::{PatternList, PatternRule};
use thiserror::Error;

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum SavePatternsError {
    #[error(transparent)]
    Rejected(#[from] PatternError),
    #[error(transparent)]
    NotSaved(#[from] StoreError),
}

/// Replaces the patterns once they are stored. On an error the patterns in use stay as they were,
/// because the settings window tells the viewer whether the save succeeded.
pub async fn save_patterns(
    ports: &Ports,
    session: &mut Session,
    rules: Vec<PatternRule>,
) -> Result<(), SavePatternsError> {
    let patterns = PatternList::new(rules)?;
    if let Some(signed_in) = session.signed_in_mut() {
        let mut settings = signed_in.settings().clone();
        settings.set_patterns(patterns);
        if let Err(error) = ports.settings_store.save(&settings).await {
            tracing::warn!(%error, "Could not save patterns");
            return Err(error.into());
        }
        *signed_in.settings_mut() = settings;
    }
    build_display::publish(ports, session).await;
    settings::publish(ports, session).await;
    Ok(())
}
