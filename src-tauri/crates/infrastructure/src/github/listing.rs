use super::{
    GitHubSource, convert,
    graph_errors::{search_nodes, summary_nodes},
    response::{GraphError, List, Nodes},
    unavailable,
};
use pr_nudger_application::{credentials::SecretToken, errors::SourceError};
use pr_nudger_domain::{departure::SearchCutoffs, identity::Login};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use url::Url;

pub(super) const LIST: &str = include_str!("queries/list.graphql");
const SEARCH_LIMIT: usize = 100;
const SUMMARY_BATCH: usize = 20;

impl GitHubSource {
    pub(super) async fn list(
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
            summaries.extend(summary_nodes(data.nodes, errors)?);
        }
        Ok((login, summaries, limits))
    }
}

type SearchLimits = [Option<BTreeSet<String>>; 3];

pub(super) fn cutoffs(limits: SearchLimits, summaries: &[(Value, bool)]) -> SearchCutoffs {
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
    SearchCutoffs::new(authored, requested, reviewed)
}

pub(super) fn search_ids(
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
    for node in search_nodes(nodes, errors, &searches)? {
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
