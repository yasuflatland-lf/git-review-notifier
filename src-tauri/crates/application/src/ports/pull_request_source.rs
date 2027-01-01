use crate::{credentials::SecretToken, errors::SourceError, fetched::Fetched};
use async_trait::async_trait;
use pr_nudger_domain::{identity::Account, pull_request::Snapshot};

#[async_trait]
pub trait PullRequestSource: Send + Sync {
    async fn fetch(
        &self,
        account: &Account,
        token: &SecretToken,
        previous: Option<&Snapshot>,
    ) -> Result<Fetched, SourceError>;
}
