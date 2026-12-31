use crate::{ports::Ports, session::Session, settings::change_settings};
use grn_domain::settings::View;

pub async fn set_view(ports: &Ports, session: &mut Session, view: View) {
    change_settings(ports, session, |settings| settings.set_view(view)).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        errors::StoreError,
        testing::{Doubles, ScreenEventsCall, SettingsStoreCall, panel, repository, with_request},
        view_state::PanelAccess,
    };
    use grn_domain::{attention::AttentionCategory, section::SectionKey};

    #[tokio::test]
    async fn views_are_saved() {
        let doubles = Doubles::default();
        let ports = doubles.ports();
        let mut session = with_request("kai", false);
        let state = panel(&session);
        assert_eq!(state.access, PanelAccess::LoggedIn);
        assert_eq!(state.view, View::ForYou);
        assert_eq!(
            state.tree.sections()[0].key(),
            &SectionKey::Category(AttentionCategory::Review)
        );
        set_view(&ports, &mut session, View::ByRepository).await;
        let by_repo = session.signed_in().unwrap().settings().clone();
        assert_eq!(by_repo.view(), View::ByRepository);
        let key = SectionKey::Repository(repository());
        assert_eq!(panel(&session).tree.sections()[0].key(), &key);
        assert_eq!(
            doubles.settings_store.calls.get(),
            [SettingsStoreCall::Save(Box::new(by_repo))]
        );
        assert_view_published(&doubles);
    }

    #[tokio::test]
    async fn failed_save_still_switches_the_view_and_publishes() {
        let doubles = Doubles::default();
        let ports = doubles.ports();
        let mut session = with_request("kai", true);
        doubles
            .settings_store
            .save
            .push(Err(StoreError::Failed("full".into())));

        set_view(&ports, &mut session, View::ByRepository).await;
        assert_eq!(
            session.signed_in().unwrap().settings().view(),
            View::ByRepository
        );
        assert_view_published(&doubles);
    }

    fn assert_view_published(doubles: &Doubles) {
        assert!(matches!(
            doubles.screen_events.calls.get().as_slice(),
            [ScreenEventsCall::PanelChanged(panel), ScreenEventsCall::SettingsChanged(settings)]
                if panel.view == View::ByRepository && settings.settings.view() == View::ByRepository
        ));
    }
}
