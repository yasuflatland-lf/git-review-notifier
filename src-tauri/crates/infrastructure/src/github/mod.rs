mod convert;
mod endpoints;
mod response;
mod transport;

#[cfg(test)]
mod tests;

use async_trait::async_trait;
use convert::Listed;
use grn_application::{
    credentials::SecretToken,
    errors::SourceError,
    fetched::Fetched,
    ports::{Clock, PullRequestSource},
};
use grn_domain::{
    departure::Departure,
    identity::{Account, Login, PullRequestRef, Viewer},
    pull_request::{PullRequestSnapshot, Snapshot},
    time::Timestamp,
};
use reqwest::Client;
use response::{Detail, GraphError, List, Nodes, PullRequest};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fmt::Write, sync::Arc};
use url::Url;

const LIST: &str = include_str!("queries/list.graphql");
const DEPARTED: &str = include_str!("queries/departed.graphql");
const DETAIL: &str = include_str!("queries/detail.graphql");
// Stop after 1,000 contexts. Keep the previous entry if the result is still incomplete.
const MAX_PAGES: usize = 10;
const SEARCH_LIMIT: usize = 100;
const SUMMARY_BATCH: usize = 20;

fn unavailable(operation: &str, reason: &str) -> SourceError {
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

    async fn list(
        &self,
        endpoint: &Url,
        token: &SecretToken,
    ) -> Result<(Login, Vec<(Value, bool)>, SearchLimits), SourceError> {
        let (list, errors) = self
            .request::<List>(endpoint, token, LIST, "Search", json!({}))
            .await?;
        let login = Login::new(&list.viewer.login)
            .map_err(|_| unavailable("Search", "invalid viewer login"))?;
        let (ids, limits) = search_ids(list, errors)?;
        let mut summaries = Vec::new();
        for batch in ids.chunks(SUMMARY_BATCH) {
            let (data, errors) = self
                .request::<Nodes<Value>>(endpoint, token, LIST, "Summaries", json!({"ids":batch}))
                .await?;
            if data.nodes.len() != batch.len() {
                return Err(unavailable("Summaries", "unexpected node count"));
            }
            summaries.extend(node_results(data.nodes, errors, None)?);
        }
        Ok((login, summaries, limits))
    }

    async fn departures(
        &self,
        endpoint: &Url,
        token: &SecretToken,
        missing: &[&PullRequestRef],
    ) -> Vec<Departure> {
        let mut departures = Vec::new();
        'batches: for batch in missing.chunks(SUMMARY_BATCH) {
            let (query, variables) = departure_query(batch);
            let (data, errors) = match self
                .request::<Value>(endpoint, token, &query, "Departed", variables)
                .await
            {
                Ok(response) => response,
                Err(error) => {
                    tracing::warn!(operation = "Departed", ?error, "Could not look up batch");
                    continue;
                }
            };
            // Transport logs GraphQL errors. Only errors scoped to an alias or
            // access restrictions on null results allow a partial batch.
            let mut failed = BTreeSet::new();
            for error in &errors {
                match error.path.as_deref() {
                    Some([Value::String(alias), ..]) if alias.starts_with("pr") => {
                        failed.insert(alias.as_str());
                    }
                    None if matches!(error.kind.as_deref(), Some("FORBIDDEN" | "NOT_FOUND")) => {}
                    _ => continue 'batches,
                }
            }
            for (i, reference) in batch.iter().enumerate() {
                let alias = format!("pr{i}");
                if failed.contains(alias.as_str()) {
                    continue;
                }
                let node = &data[&alias]["pullRequest"];
                match convert::departure(reference, node) {
                    Ok(Some(departure)) => departures.push(departure),
                    Ok(None) => {}
                    Err(_) => tracing::warn!(
                        operation = "Departed",
                        index = i,
                        "Skipping unreadable pull request"
                    ),
                }
            }
        }
        departures.sort_by_key(|(closed_at, _)| std::cmp::Reverse(*closed_at));
        departures
            .into_iter()
            .map(|(_, departure)| departure)
            .collect()
    }

    async fn detail_page(
        &self,
        endpoint: &Url,
        token: &SecretToken,
        id: &str,
        cursor: Option<&str>,
    ) -> Result<PullRequest, SourceError> {
        let (data, errors) = self
            .request::<Detail>(
                endpoint,
                token,
                DETAIL,
                "Detail",
                json!({"id":id,"cursor":cursor}),
            )
            .await?;
        if !errors.is_empty() {
            return Err(unavailable("Detail", "incomplete data"));
        }
        Ok(data.node)
    }

    async fn detail(
        &self,
        endpoint: &Url,
        token: &SecretToken,
        listed: &Listed,
    ) -> Result<PullRequest, SourceError> {
        let id = &listed.id;
        let mut detail = self.detail_page(endpoint, token, id, None).await?;
        if listed.failing() {
            let contexts = detail.contexts_mut()?;
            for _ in 1..MAX_PAGES {
                if !contexts.page_info.has_next_page {
                    break;
                }
                let cursor = contexts
                    .page_info
                    .end_cursor
                    .as_deref()
                    .ok_or_else(|| unavailable("Detail", "missing check cursor"))?;
                let mut page = self.detail_page(endpoint, token, id, Some(cursor)).await?;
                let next = page.contexts_mut()?;
                contexts.nodes.append(&mut next.nodes);
                std::mem::swap(&mut contexts.page_info, &mut next.page_info);
            }
            if contexts.page_info.has_next_page {
                return Err(unavailable("Detail", "too many check pages"));
            }
        }
        Ok(detail)
    }
}

impl PullRequest {
    fn contexts_mut(&mut self) -> Result<&mut response::Contexts, SourceError> {
        self.commits
            .nodes
            .last_mut()
            .and_then(|head| head.commit.status_check_rollup.as_mut())
            .map(|rollup| &mut rollup.contexts)
            .ok_or_else(|| unavailable("Detail", "missing check contexts"))
    }
}

/// Returns each readable node with a flag that is true when an error touched it. An error on a
/// hidden `requestedReviewer` does not count. For a search, each alias names a range in the concatenated
/// nodes. Summary errors index a single list directly.
fn node_results(
    nodes: Vec<Value>,
    errors: Vec<GraphError>,
    searches: Option<&[(&str, std::ops::Range<usize>)]>,
) -> Result<Vec<(Value, bool)>, SourceError> {
    let operation = if searches.is_some() {
        "Search"
    } else {
        "Summaries"
    };
    let mut failed = vec![false; nodes.len()];
    let mut pathless_forbidden = false;
    for error in errors {
        let denied = error.kind.as_deref() == Some("FORBIDDEN");
        let Some(path) = error.path.as_deref() else {
            if denied {
                tracing::warn!(operation, "GitHub restricted access to pull requests");
                pathless_forbidden = true;
                continue;
            }
            return Err(unavailable(operation, "unexpected GraphQL error path"));
        };
        let (offset, end, path) = match (searches, path) {
            (Some(lists), [key, rest @ ..]) => {
                let (_, range) = lists
                    .iter()
                    .find(|(name, _)| key == name)
                    .ok_or_else(|| unavailable(operation, "unexpected GraphQL error path"))?;
                (range.start, range.end, rest)
            }
            (None, path) => (0, nodes.len(), path),
            _ => return Err(unavailable(operation, "unexpected GraphQL error path")),
        };
        let [key, index, fields @ ..] = path else {
            return Err(unavailable(operation, "unexpected GraphQL error path"));
        };
        let index = index
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .filter(|&i| key == "nodes" && i < end - offset)
            .ok_or_else(|| unavailable(operation, "invalid node index"))?
            + offset;
        if nodes[index].is_null() {
            let deleted = searches.is_none() && error.kind.as_deref() == Some("NOT_FOUND");
            if !denied && !deleted {
                return Err(unavailable(operation, "unexpected GraphQL node error"));
            }
        } else if searches.is_some() {
            return Err(unavailable(operation, "unexpected GraphQL node error"));
        } else if fields.iter().any(|v| v == "requestedReviewer") {
            continue;
        }
        failed[index] = true;
    }
    let mut result = Vec::new();
    for (index, (node, failed)) in nodes.into_iter().zip(failed).enumerate() {
        if !node.is_null() {
            result.push((node, failed));
        } else if pathless_forbidden || failed {
            tracing::warn!(
                operation,
                index,
                "Skipping inaccessible or deleted pull request"
            );
        } else {
            return Err(unavailable(operation, "unexplained null node"));
        }
    }
    Ok(result)
}

fn departure_query(batch: &[&PullRequestRef]) -> (String, Value) {
    let mut variables = json!({});
    let mut declarations = String::new();
    let mut fields = String::new();
    for (i, reference) in batch.iter().enumerate() {
        let repo = reference.repository();
        variables[format!("owner{i}")] = json!(repo.owner());
        variables[format!("name{i}")] = json!(repo.name());
        variables[format!("number{i}")] = json!(reference.number());
        writeln!(
            declarations,
            "$owner{i}: String! $name{i}: String! $number{i}: Int!"
        )
        .unwrap();
        writeln!(
            fields,
            "pr{i}: repository(owner: $owner{i}, name: $name{i}) {{
                pullRequest(number: $number{i}) {{ ...DepartureFields }}
            }}"
        )
        .unwrap();
    }
    let query = format!(
        "query Departed({declarations}) {{ rateLimit {{ cost remaining resetAt }} {fields} }}\n{DEPARTED}"
    );
    (query, variables)
}

type SearchLimits = [Option<BTreeSet<String>>; 3];

struct Cutoffs {
    authored: Option<Timestamp>,
    requested: Option<Timestamp>,
    reviewed: Option<Timestamp>,
}

impl Cutoffs {
    fn new(limits: SearchLimits, summaries: &[(Value, bool)]) -> Self {
        let [authored, requested, reviewed] = limits.map(|ids| {
            let ids = ids?;
            summaries
                .iter()
                .filter_map(|(node, _)| {
                    if !ids.contains(node["id"].as_str()?) {
                        return None;
                    }
                    convert::timestamp(node["updatedAt"].as_str()?).ok()
                })
                .min()
        });
        Self {
            authored,
            requested,
            reviewed,
        }
    }

    fn fell_off(&self, old: &PullRequestSnapshot, viewer: &Login) -> bool {
        let older = |cutoff: Option<Timestamp>| cutoff.is_some_and(|time| old.updated_at() < time);
        if old.author().login() == viewer {
            return older(self.authored);
        }
        match (
            !old.review_requests().is_empty(),
            old.viewer_latest_review().is_some(),
        ) {
            (true, false) => older(self.requested),
            (false, true) => older(self.reviewed),
            // With both signals or neither, either search could have included it.
            _ => older(self.requested) && older(self.reviewed),
        }
    }
}

fn search_ids(
    list: List,
    errors: Vec<GraphError>,
) -> Result<(Vec<String>, SearchLimits), SourceError> {
    let mut nodes = Vec::new();
    let searches = [
        ("authored", list.authored),
        ("requested", list.requested),
        ("reviewed", list.reviewed),
    ]
    .map(|(name, result)| {
        let start = nodes.len();
        nodes.extend(result.nodes);
        (name, start..nodes.len())
    });
    let limits = searches.each_ref().map(|(_, range)| {
        (range.len() >= SEARCH_LIMIT).then(|| {
            nodes[range.clone()]
                .iter()
                .filter_map(|node| node["id"].as_str().map(str::to_owned))
                .collect()
        })
    });
    let mut ids = Vec::new();
    let mut seen = BTreeSet::new();
    for (node, _) in node_results(nodes, errors, Some(&searches))? {
        let id = node["id"]
            .as_str()
            .filter(|id| !id.is_empty())
            .ok_or_else(|| unavailable("Search", "missing pull request ID"))?;
        if seen.insert(id.to_owned()) {
            ids.push(id.to_owned());
        }
    }
    Ok((ids, limits))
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
        let cutoffs = Cutoffs::new(limits, &summaries);
        let mut requests = Vec::new();
        let mut successes = 0;
        let mut failures = 0;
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
            let mut operation = "Summaries";
            let result = match listed {
                Ok(item) if item.needs_detail(old) => {
                    operation = "Detail";
                    match self.detail(&endpoint, token, &item).await {
                        Ok(detail) => {
                            successes += 1;
                            item.snapshot(reference.clone(), old, Some(detail))
                        }
                        Err(SourceError::Unavailable) => {
                            failures += 1;
                            Err("detail unavailable".into())
                        }
                        Err(error) => return Err(error),
                    }
                }
                Ok(item) => item.snapshot(reference.clone(), old, None),
                Err(reason) => Err(reason),
            };
            match result {
                Ok(snapshot) => requests.push(snapshot),
                Err(reason) => {
                    tracing::warn!(operation, ?reference, %reason, "Could not refresh pull request");
                    requests.extend(old.cloned());
                }
            }
        }
        if successes == 0 && failures > 0 && (previous.is_none() || failures > 1) {
            tracing::warn!(operation = "Detail", failures, "All detail requests failed");
            return Err(SourceError::Unavailable);
        }
        let viewer = Viewer::new(Account::new(account.host().clone(), login));
        let snapshot = Snapshot::new(self.now(), viewer, requests)
            .map_err(|_| unavailable("Summaries", "invalid snapshot"))?;
        let missing: Vec<_> = previous
            .into_iter()
            .flat_map(|s| s.pull_requests())
            .filter(|(reference, old)| {
                !snapshot.pull_requests().contains_key(*reference)
                    && !cutoffs.fell_off(old, account.login())
            })
            .map(|(reference, _)| reference)
            .collect();
        let departed = self.departures(&endpoint, token, &missing).await;
        Ok(Fetched {
            departed,
            snapshot,
            truncated,
        })
    }
}
