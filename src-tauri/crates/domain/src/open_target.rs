use crate::identity::Host;
use url::Url;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum OpenTargetError {
    #[error("invalid URL")]
    InvalidUrl,
    #[error("expected HTTPS")]
    InsecureScheme,
    #[error("unexpected URL host")]
    HostMismatch,
    #[error("unexpected URL credentials")]
    UrlCredentials,
    #[error("unexpected URL port")]
    UnexpectedPort,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenTarget(Url);

impl OpenTarget {
    pub fn new(url: &str, host: &Host) -> Result<Self, OpenTargetError> {
        let parsed = Url::parse(url).map_err(|_| OpenTargetError::InvalidUrl)?;
        if parsed.scheme() != "https" {
            return Err(OpenTargetError::InsecureScheme);
        }
        if parsed.host_str() != Some(host.as_str()) {
            return Err(OpenTargetError::HostMismatch);
        }
        if !parsed.username().is_empty() || parsed.password().is_some() {
            return Err(OpenTargetError::UrlCredentials);
        }
        if parsed.port().is_some() {
            return Err(OpenTargetError::UnexpectedPort);
        }
        Ok(Self(parsed))
    }

    /// The pull request's checks tab: this target's text followed by `/checks`.
    pub fn checks_tab(&self) -> Result<OpenTarget, OpenTargetError> {
        Url::parse(&format!("{}/checks", self.as_str()))
            .map(Self)
            .map_err(|_| OpenTargetError::InvalidUrl)
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}
