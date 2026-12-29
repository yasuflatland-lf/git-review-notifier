use crate::{ports::Ports, session::Session};
use grn_domain::{error::ValueError, identity::Host, open_target::OpenTarget};

#[derive(Clone, Debug, thiserror::Error, PartialEq, Eq)]
#[error(transparent)]
pub struct OpenError(#[from] ValueError);

pub async fn open_target(ports: &Ports, session: &Session, url: &str) -> Result<(), OpenError> {
    let host = match &session.account {
        Some(account) => account.host().clone(),
        None => Host::new("github.com")?,
    };
    let target = OpenTarget::new(url, &host)?;
    ports.browser.open(&target).await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Doubles;
    use grn_domain::identity::{Account, Login};

    #[tokio::test]
    async fn logged_in_refuses_another_host() {
        let doubles = Doubles::default();
        let account = Account::new(Host::new("github.com").unwrap(), Login::new("me").unwrap());
        let session = Session {
            account: Some(account),
            ..Session::default()
        };
        assert_eq!(
            open_target(&doubles.ports(), &session, "https://example.org/").await,
            Err(OpenError(ValueError::HostMismatch))
        );
        assert!(doubles.browser.calls.get().is_empty());
    }

    #[tokio::test]
    async fn logged_out_only_opens_github_https_links() {
        let doubles = Doubles::default();
        let ports = doubles.ports();
        let session = Session::default();
        for (url, error) in [
            ("https://example.org/", ValueError::HostMismatch),
            ("http://github.com/", ValueError::InsecureScheme),
        ] {
            assert_eq!(
                open_target(&ports, &session, url).await,
                Err(OpenError(error))
            );
        }
        assert!(doubles.browser.calls.get().is_empty());
        let url = "https://github.com/login/device";
        open_target(&ports, &session, url).await.unwrap();
        assert_eq!(doubles.browser.calls.get()[0].as_str(), url);
    }
}
