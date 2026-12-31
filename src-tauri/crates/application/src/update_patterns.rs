use crate::{ports::Ports, session::Session, settings::change_settings};
pub use grn_domain::grouping::PatternError;
use grn_domain::grouping::{PatternList, PatternRule};

pub async fn save_patterns(
    ports: &Ports,
    session: &mut Session,
    rules: Vec<PatternRule>,
) -> Result<(), PatternError> {
    let patterns = PatternList::new(rules)?;
    change_settings(ports, session, |settings| settings.set_patterns(patterns)).await;
    Ok(())
}
