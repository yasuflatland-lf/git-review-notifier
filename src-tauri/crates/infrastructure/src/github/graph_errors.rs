use super::{response::GraphError, unavailable};
use pr_nudger_application::errors::SourceError;
use serde_json::Value;
use std::ops::Range;

/// Each search covers a range in the concatenated nodes. Only forbidden nodes may be missing.
pub(super) fn search_nodes(
    nodes: Vec<Value>,
    errors: Vec<GraphError>,
    searches: &[(&str, Range<usize>)],
) -> Result<Vec<Value>, SourceError> {
    let operation = "Search";
    let mut failed = vec![false; nodes.len()];
    let mut pathless_forbidden = false;
    for error in errors {
        let Some(path) = error_path(&error, operation)? else {
            pathless_forbidden = true;
            continue;
        };
        let Some((key, rest)) = path.split_first() else {
            return Err(unavailable(operation, "unexpected GraphQL error path"));
        };
        let (_, range) = searches
            .iter()
            .find(|(name, _)| key == name)
            .ok_or_else(|| unavailable(operation, "unexpected GraphQL error path"))?;
        let (index, _) = node_path(rest, range.clone(), operation)?;
        if !nodes[index].is_null() || error.kind.as_deref() != Some("FORBIDDEN") {
            return Err(unavailable(operation, "unexpected GraphQL node error"));
        }
        failed[index] = true;
    }
    Ok(readable(nodes, failed, pathless_forbidden, operation)?
        .into_iter()
        .map(|(node, _)| node)
        .collect())
}

/// Mark readable summaries touched by errors, except those on a hidden requested reviewer.
pub(super) fn summary_nodes(
    nodes: Vec<Value>,
    errors: Vec<GraphError>,
) -> Result<Vec<(Value, bool)>, SourceError> {
    let operation = "Summaries";
    let mut failed = vec![false; nodes.len()];
    let mut pathless_forbidden = false;
    for error in errors {
        let Some(path) = error_path(&error, operation)? else {
            pathless_forbidden = true;
            continue;
        };
        let (index, fields) = node_path(path, 0..nodes.len(), operation)?;
        if nodes[index].is_null() {
            if !matches!(error.kind.as_deref(), Some("FORBIDDEN" | "NOT_FOUND")) {
                return Err(unavailable(operation, "unexpected GraphQL node error"));
            }
        } else if fields.iter().any(|v| v == "requestedReviewer") {
            continue;
        }
        failed[index] = true;
    }
    readable(nodes, failed, pathless_forbidden, operation)
}

fn error_path<'a>(
    error: &'a GraphError,
    operation: &str,
) -> Result<Option<&'a [Value]>, SourceError> {
    match error.path.as_deref() {
        Some(path) => Ok(Some(path)),
        None if error.kind.as_deref() == Some("FORBIDDEN") => {
            tracing::warn!(operation, "GitHub restricted access to pull requests");
            Ok(None)
        }
        None => Err(unavailable(operation, "unexpected GraphQL error path")),
    }
}

fn node_path<'a>(
    path: &'a [Value],
    range: Range<usize>,
    operation: &str,
) -> Result<(usize, &'a [Value]), SourceError> {
    let [key, index, fields @ ..] = path else {
        return Err(unavailable(operation, "unexpected GraphQL error path"));
    };
    let index = index
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .filter(|&i| key == "nodes" && i < range.len())
        .ok_or_else(|| unavailable(operation, "invalid node index"))?
        + range.start;
    Ok((index, fields))
}

fn readable(
    nodes: Vec<Value>,
    failed: Vec<bool>,
    pathless_forbidden: bool,
    operation: &str,
) -> Result<Vec<(Value, bool)>, SourceError> {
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
