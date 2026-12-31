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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Doubles, SettingsStoreCall, signed_in};
    use grn_domain::grouping::PatternKind;

    fn rule(text: &str, enabled: bool) -> PatternRule {
        PatternRule::new(PatternKind::FillInTemplate, text.into(), enabled)
    }

    #[tokio::test]
    async fn replacement_preserves_disabled_templates_as_entered() {
        let doubles = Doubles::default();
        let mut session = signed_in();
        session
            .signed_in_mut()
            .unwrap()
            .settings_mut()
            .set_patterns(PatternList::new(vec![rule("Old-{id}", true)]).unwrap());
        let rules = vec![rule("{bad}", false), rule("Fix-{id}", true)];
        save_patterns(&doubles.ports(), &mut session, rules.clone())
            .await
            .unwrap();
        let settings = session.signed_in().unwrap().settings().clone();
        assert_eq!(settings.patterns(), rules);
        assert_eq!(
            doubles.settings_store.calls.get(),
            [SettingsStoreCall::Save(Box::new(settings))]
        );
        assert_eq!(doubles.screen_events.calls.get().len(), 2);
    }
}
