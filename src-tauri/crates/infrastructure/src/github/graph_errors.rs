use super::{response::GraphError, unavailable};
use grn_application::errors::SourceError;
use serde_json::Value;

/// Returns each readable node with a flag that is true when an error touched it. An error on a
/// hidden `requestedReviewer` does not count. For a search, each alias names a range in the concatenated
/// nodes. Summary errors index a single list directly.
pub(super) fn node_results(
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
