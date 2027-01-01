mod convert;
mod departed;
mod detail;
mod endpoints;
mod graph_errors;
mod listed;
mod listing;
mod rate_limit;
mod response;
mod transport;

#[cfg(test)]
mod tests;

use async_trait::async_trait;
use detail::Detailed;
use listed::Listed;
use listing::cutoffs;
use pr_nudger_application::{
    credentials::SecretToken,
    errors::SourceError,
    fetched::Fetched,
    ports::{Clock, PullRequestSource},
};
use pr_nudger_domain::{
    departure,
    identity::{Account, PullRequestRef, Viewer},
    pull_request::{PullRequestSnapshot, Snapshot},
    refresh::{self, DetailRequest, Refresh, RefreshError},
    time::Timestamp,
};
use reqwest::Client;
use serde_json::Value;
use std::sync::Arc;
use url::Url;

pub(super) fn unavailable(operation: &str, reason: &str) -> SourceError {
    tracing::warn!(operation, reason, "Invalid GitHub response");
    SourceError::Unavailable
}

pub struct GitHubSource {
    http: Client,
    clock: Arc<dyn Clock>,
    #[cfg(test)]
    endpoint: Option<Url>,
}

impl GitHubSource {
    pub fn new(http: Client, clock: Arc<dyn Clock>) -> Self {
        Self {
            http,
            clock,
            #[cfg(test)]
            endpoint: None,
        }
    }

    fn now(&self) -> Timestamp {
        self.clock.now().max(Timestamp::new(0))
    }

    async fn refresh_all(
        &self,
        endpoint: &Url,
        token: &SecretToken,
        account: &Account,
        previous: Option<&Snapshot>,
        summaries: Vec<(Value, bool)>,
    ) -> Result<Vec<Refresh>, SourceError> {
        let mut refreshes = Vec::new();
        for (node, failed) in summaries {
            if matches!(node["state"].as_str(), Some("CLOSED" | "MERGED")) {
                continue;
            }
            let reference = match convert::reference(&node, account.host()) {
                Ok(reference) => reference,
                Err(reason) => {
                    tracing::warn!(operation = "Summaries", %reason, "Invalid pull request reference");
                    return Err(SourceError::Unavailable);
                }
            };
            let old = previous.and_then(|s| s.pull_requests().get(&reference));
            let listed = if failed {
                Err("GraphQL error on summary node".into())
            } else {
                Listed::new(node, account)
            };
            refreshes.push(
                self.refresh_one(endpoint, token, reference, old, listed)
                    .await?,
            );
        }
        Ok(refreshes)
    }

    async fn refresh_one(
        &self,
        endpoint: &Url,
        token: &SecretToken,
        reference: PullRequestRef,
        old: Option<&PullRequestSnapshot>,
        listed: convert::Result<Listed>,
    ) -> Result<Refresh, SourceError> {
        let (detail, result) = match listed {
            Ok(item) if item.needs_detail(old) => {
                match self.detail(endpoint, token, &item.id, item.rollup()).await {
                    Ok(detail) => (
                        DetailRequest::Succeeded,
                        Detailed::new(detail, item.viewer(), reference.host(), item.rollup())
                            .and_then(|detail| item.snapshot(reference.clone(), old, Some(detail))),
                    ),
                    Err(SourceError::Unavailable) => {
                        (DetailRequest::Failed, Err("detail unavailable".into()))
                    }
                    Err(error) => return Err(error),
                }
            }
            Ok(item) => (
                DetailRequest::NotNeeded,
                item.snapshot(reference.clone(), old, None),
            ),
            Err(reason) => (DetailRequest::NotNeeded, Err(reason)),
        };
        Ok(match result {
            Ok(snapshot) => Refresh::current(snapshot, detail),
            Err(reason) => {
                let operation = if detail == DetailRequest::NotNeeded {
                    "Summaries"
                } else {
                    "Detail"
                };
                tracing::warn!(operation, ?reference, %reason, "Could not refresh pull request");
                Refresh::unreadable(reference, detail)
            }
        })
    }
}

#[async_trait]
impl PullRequestSource for GitHubSource {
    async fn fetch(
        &self,
        account: &Account,
        token: &SecretToken,
        previous: Option<&Snapshot>,
    ) -> Result<Fetched, SourceError> {
        let previous = previous.filter(|s| s.viewer().account() == account);
        let endpoint = endpoints::graphql(account.host());
        #[cfg(test)]
        let endpoint = self.endpoint.clone().unwrap_or(endpoint);
        let (login, summaries, limits) = self.list(&endpoint, token).await?;
        let truncated = limits.iter().any(Option::is_some);
        let cutoffs = cutoffs(limits, &summaries);
        let refreshes = self
            .refresh_all(&endpoint, token, account, previous, summaries)
            .await?;
        let failures = refreshes
            .iter()
            .filter(|r| r.detail() == DetailRequest::Failed)
            .count();
        let viewer = Viewer::new(Account::new(account.host().clone(), login));
        let snapshot = refresh::assemble(self.now(), viewer, previous, refreshes).map_err(
            |error| match error {
                RefreshError::AllDetailsFailed => {
                    tracing::warn!(operation = "Detail", failures, "All detail requests failed");
                    SourceError::Unavailable
                }
                RefreshError::DuplicatePullRequest => unavailable("Summaries", "invalid snapshot"),
            },
        )?;
        let missing = previous.map_or_else(Vec::new, |previous| {
            departure::lookup_candidates(
                previous,
                &snapshot,
                &cutoffs,
                &Viewer::new(account.clone()),
            )
        });
        let departed = self.departures(&endpoint, token, &missing).await;
        Ok(Fetched {
            departed,
            snapshot,
            truncated,
        })
    }
}
