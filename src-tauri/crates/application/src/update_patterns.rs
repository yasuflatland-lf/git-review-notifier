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
    use grn_domain::grouping::{PatternKind, TemplateError};

    fn rule(text: &str, enabled: bool) -> PatternRule {
        PatternRule::new(PatternKind::FillInTemplate, text.into(), enabled)
    }

    #[tokio::test]
    async fn rejected_list_reports_the_original_index_and_changes_nothing() {
        let doubles = Doubles::default();
        let mut session = signed_in();
        let before = session.clone();
        let rules = vec![rule("", false), rule("Fix-{id}", true), rule("{id}", true)];
        assert_eq!(
            save_patterns(&doubles.ports(), &mut session, rules).await,
            Err(PatternError {
                index: 2,
                error: TemplateError::NothingBeforeId
            })
        );
        assert_eq!(session, before);
        assert!(doubles.settings_store.calls.get().is_empty());
        assert!(doubles.screen_events.calls.get().is_empty());
        assert!(doubles.tray.calls.get().is_empty());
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
