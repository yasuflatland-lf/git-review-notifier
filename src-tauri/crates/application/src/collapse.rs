use crate::{
    build_display::publish, ports::Ports, session::Session, settings::change_panel_settings,
};
use grn_domain::settings::CollapseKey;

pub async fn set_collapsed(
    ports: &Ports,
    session: &mut Session,
    key: CollapseKey,
    collapsed: bool,
) {
    if !session.query.is_empty() {
        publish(ports, session).await;
        return;
    }
    change_panel_settings(ports, session, |settings| {
        settings.set_collapsed(key, collapsed)
    })
    .await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        build_display::set_query,
        testing::{Doubles, SettingsStoreCall, panel, repository, with_request},
    };
    use grn_domain::{attention::AttentionCategory, section::SectionKey, settings::View};

    #[tokio::test]
    async fn search_preserves_the_saved_collapse_state() {
        let doubles = Doubles::default();
        let ports = doubles.ports();
        let mut session = with_request("kai", false);
        let key = CollapseKey::Section(SectionKey::Category(AttentionCategory::Review));
        set_query(&ports, &mut session, "retry").await;
        set_collapsed(&ports, &mut session, key, true).await;
        set_query(&ports, &mut session, "").await;
        assert!(doubles.settings_store.calls.get().is_empty());
        assert!(!panel(&session).tree.sections()[0].collapsed());
        assert_eq!(doubles.screen_events.calls.get().len(), 3);
    }

    #[tokio::test]
    async fn collapse_is_saved() {
        let doubles = Doubles::default();
        let ports = doubles.ports();
        let mut session = with_request("kai", false);
        session
            .settings
            .as_mut()
            .unwrap()
            .set_view(View::ByRepository);
        let key = SectionKey::Repository(repository());
        set_collapsed(
            &ports,
            &mut session,
            CollapseKey::Section(key.clone()),
            true,
        )
        .await;
        assert!(panel(&session).tree.sections()[0].collapsed());
        let collapsed = session.settings.clone().unwrap();
        set_collapsed(&ports, &mut session, CollapseKey::Section(key), false).await;
        assert!(!panel(&session).tree.sections()[0].collapsed());
        assert_eq!(
            doubles.settings_store.calls.get(),
            [
                SettingsStoreCall::Save(Box::new(collapsed)),
                SettingsStoreCall::Save(Box::new(session.settings.unwrap())),
            ]
        );
        assert_eq!(doubles.screen_events.calls.get().len(), 2);
    }
}
