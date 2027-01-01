use super::{
    GitHubSource,
    convert::{Result, build_actor, timestamp},
    response::GraphError,
};
use pr_nudger_application::credentials::SecretToken;
use pr_nudger_domain::{
    departure::{Departure, DepartureOutcome},
    identity::PullRequestRef,
    time::Timestamp,
};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fmt::Write};
use url::Url;

const DEPARTURE_BATCH: usize = 20;
const DEPARTED: &str = include_str!("queries/departed.graphql");

impl GitHubSource {
    pub(super) async fn departures(
        &self,
        endpoint: &Url,
        token: &SecretToken,
        missing: &[&PullRequestRef],
    ) -> Vec<Departure> {
        let mut departures = Vec::new();
        for batch in missing.chunks(DEPARTURE_BATCH) {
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
            let Some(failed) = failed_aliases(&errors) else {
                continue;
            };
            for (i, reference) in batch.iter().enumerate() {
                let alias = format!("pr{i}");
                if failed.contains(alias.as_str()) {
                    continue;
                }
                let node = &data[&alias]["pullRequest"];
                match departure(reference, node) {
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
}

fn failed_aliases(errors: &[GraphError]) -> Option<BTreeSet<&str>> {
    // Transport logs GraphQL errors. Only errors scoped to an alias or
    // access restrictions on null results allow a partial batch.
    let mut failed = BTreeSet::new();
    for error in errors {
        match error.path.as_deref() {
            Some([Value::String(alias), ..]) if alias.starts_with("pr") => {
                failed.insert(alias.as_str());
            }
            None if matches!(error.kind.as_deref(), Some("FORBIDDEN" | "NOT_FOUND")) => {}
            _ => return None,
        }
    }
    Some(failed)
}

pub(super) fn departure_query(batch: &[&PullRequestRef]) -> (String, Value) {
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

pub(super) fn departure(
    reference: &PullRequestRef,
    node: &Value,
) -> Result<Option<(Timestamp, Departure)>> {
    let (outcome, by) = match node["state"].as_str() {
        Some("OPEN") => return Ok(None),
        Some("MERGED") => (
            DepartureOutcome::Merged,
            node.get("mergedBy").ok_or("missing merger")?,
        ),
        Some("CLOSED") => {
            let events = node["timelineItems"]["nodes"]
                .as_array()
                .ok_or("invalid close events")?;
            let by = match events.last() {
                None => &Value::Null,
                Some(event) => event.get("actor").ok_or("missing closer")?,
            };
            (DepartureOutcome::Closed, by)
        }
        _ => return Err("unknown pull request state".into()),
    };
    let closed_at = timestamp(node["closedAt"].as_str().ok_or("missing close time")?)?;
    let actor = if by.is_null() {
        None
    } else {
        Some(build_actor(
            by["__typename"].as_str().ok_or("missing actor type")?,
            by["login"].as_str().ok_or("missing actor login")?,
            String::new(),
        )?)
    };
    Ok(Some((
        closed_at,
        Departure::new(reference.clone(), outcome, actor),
    )))
}
