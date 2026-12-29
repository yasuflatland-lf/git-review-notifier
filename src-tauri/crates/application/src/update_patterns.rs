use crate::{ports::Ports, session::Session, settings::change_settings};
use grn_domain::grouping::{PatternRule, TemplateError};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("invalid pattern at index {index}")]
pub struct PatternError {
    pub index: usize,
    #[source]
    pub error: TemplateError,
}

pub async fn save_patterns(
    ports: &Ports,
    session: &mut Session,
    rules: Vec<PatternRule>,
) -> Result<(), PatternError> {
    for (index, rule) in rules.iter().enumerate() {
        if rule.enabled() {
            rule.parse()
                .map_err(|error| PatternError { index, error })?;
        }
    }
    change_settings(ports, session, |settings| settings.set_patterns(rules)).await;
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
            .settings
            .as_mut()
            .unwrap()
            .add_pattern(rule("Old-{id}", true));
        let rules = vec![rule("{bad}", false), rule("Fix-{id}", true)];
        save_patterns(&doubles.ports(), &mut session, rules.clone())
            .await
            .unwrap();
        let settings = session.settings.unwrap();
        assert_eq!(settings.patterns(), rules);
        assert_eq!(
            doubles.settings_store.calls.get(),
            [SettingsStoreCall::Save(Box::new(settings))]
        );
        assert_eq!(doubles.screen_events.calls.get().len(), 2);
    }
}
