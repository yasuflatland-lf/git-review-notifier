use crate::{error::ValueError, identity::Host};
use url::Url;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenTarget(Url);

impl OpenTarget {
    pub fn new(url: &str, host: &Host) -> Result<Self, ValueError> {
        let parsed = Url::parse(url).map_err(|_| ValueError::InvalidUrl)?;
        if parsed.scheme() != "https" {
            return Err(ValueError::InsecureScheme);
        }
        if parsed.host_str() != Some(host.as_str()) {
            return Err(ValueError::HostMismatch);
        }
        if !parsed.username().is_empty() || parsed.password().is_some() {
            return Err(ValueError::UrlCredentials);
        }
        if parsed.port().is_some() {
            return Err(ValueError::UnexpectedPort);
        }
        Ok(Self(parsed))
    }

    /// The pull request's checks tab: this target's text followed by `/checks`.
    pub fn checks_tab(&self) -> Result<OpenTarget, ValueError> {
        Url::parse(&format!("{}/checks", self.as_str()))
            .map(Self)
            .map_err(|_| ValueError::InvalidUrl)
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}
