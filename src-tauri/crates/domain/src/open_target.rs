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

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}
