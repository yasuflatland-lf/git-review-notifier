use crate::{identity::Host, open_target::OpenTarget};
use std::fmt;

const REPOSITORY: &str = "yasuflatland-lf/git-review-notifier";

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum UpdateError {
    #[error("invalid app version")]
    InvalidAppVersion,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AppVersion {
    major: u64,
    minor: u64,
    patch: u64,
}

impl AppVersion {
    pub fn parse(text: &str) -> Result<AppVersion, UpdateError> {
        fn part(text: &str) -> Result<u64, UpdateError> {
            if (text.starts_with('0') && text.len() > 1)
                || !text.bytes().all(|b| b.is_ascii_digit())
            {
                return Err(UpdateError::InvalidAppVersion);
            }
            text.parse().map_err(|_| UpdateError::InvalidAppVersion)
        }

        let (major, rest) = text.split_once('.').ok_or(UpdateError::InvalidAppVersion)?;
        let (minor, patch) = rest.split_once('.').ok_or(UpdateError::InvalidAppVersion)?;
        Ok(Self {
            major: part(major)?,
            minor: part(minor)?,
            patch: part(patch)?,
        })
    }
}

impl fmt::Display for AppVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateState {
    latest: Option<AppVersion>,
    announced: Option<AppVersion>,
}

impl UpdateState {
    pub fn new(latest: Option<AppVersion>, announced: Option<AppVersion>) -> Self {
        Self { latest, announced }
    }

    pub fn latest(&self) -> Option<&AppVersion> {
        self.latest.as_ref()
    }

    pub fn announced(&self) -> Option<&AppVersion> {
        self.announced.as_ref()
    }

    pub fn with_latest(self, latest: AppVersion) -> Self {
        Self {
            latest: Some(latest),
            ..self
        }
    }

    pub fn with_announced(self, announced: AppVersion) -> Self {
        Self {
            announced: self.announced.max(Some(announced)),
            ..self
        }
    }
}

pub fn available<'a>(running: &AppVersion, state: &'a UpdateState) -> Option<&'a AppVersion> {
    state.latest().filter(|latest| *latest > running)
}

pub fn to_announce<'a>(
    running: &AppVersion,
    state: &'a UpdateState,
    logged_in: bool,
) -> Option<&'a AppVersion> {
    let version = available(running, state)?;
    (logged_in && state.announced().is_none_or(|last| last < version)).then_some(version)
}

pub fn release_page(version: &AppVersion) -> OpenTarget {
    let host = Host::new("github.com").expect("github.com is supported");
    let url = format!(
        "https://{}/{REPOSITORY}/releases/tag/v{version}",
        host.as_str()
    );
    OpenTarget::new(&url, &host).expect("the release page is on github.com")
}
