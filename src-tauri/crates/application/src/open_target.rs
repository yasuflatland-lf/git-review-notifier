use crate::{ports::Ports, session::Session};
use pr_nudger_domain::open_target::{OpenTarget, OpenTargetError};

#[derive(Clone, Debug, thiserror::Error, PartialEq, Eq)]
#[error(transparent)]
pub struct OpenError(#[from] OpenTargetError);

pub async fn open_target(ports: &Ports, session: &Session, url: &str) -> Result<(), OpenError> {
    let host = session.host();
    let target = OpenTarget::new(url, &host)?;
    ports.browser.open(&target).await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Doubles;

    #[tokio::test]
    async fn logged_in_refuses_another_host() {
        let doubles = Doubles::default();
        let session = crate::testing::signed_in();
        assert_eq!(
            open_target(&doubles.ports(), &session, "https://example.org/").await,
            Err(OpenError(OpenTargetError::HostMismatch))
        );
        assert!(doubles.browser.calls.get().is_empty());
    }

    #[tokio::test]
    async fn logged_out_only_opens_github_https_links() {
        let doubles = Doubles::default();
        let ports = doubles.ports();
        let session = crate::testing::logged_out();
        for (url, error) in [
            ("https://example.org/", OpenTargetError::HostMismatch),
            ("http://github.com/", OpenTargetError::InsecureScheme),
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
