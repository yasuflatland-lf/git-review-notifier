use crate::{ports::Ports, session::Session, settings::change_settings};
use grn_domain::identity::RepositoryName;

pub async fn set_muted(
    ports: &Ports,
    session: &mut Session,
    repository: RepositoryName,
    muted: bool,
) {
    change_settings(ports, session, |settings| {
        let host = settings.account().host().clone();
        if muted {
            settings.mute(host, repository);
        } else {
            settings.unmute(host, repository);
        }
    })
    .await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Doubles, with_review_requests};

    #[tokio::test]
    async fn muting_and_unmuting_update_the_tray_count_and_dot() {
        let doubles = Doubles::default();
        let ports = doubles.ports();
        let repository = RepositoryName::new("acme".into(), "api".into()).unwrap();
        let mut session = with_review_requests("kai", true, &[(repository.clone(), "Fix retry")]);
        set_muted(&ports, &mut session, repository.clone(), true).await;
        set_muted(&ports, &mut session, repository, false).await;
        let calls = doubles.tray.calls.get();
        assert_eq!(
            (calls[0].0.badge.count(), calls[0].0.new_activity),
            (0, false)
        );
        assert_eq!(
            (calls[1].0.badge.count(), calls[1].0.new_activity),
            (1, true)
        );
        assert_eq!(doubles.settings_store.calls.get().len(), 2);
    }
}
