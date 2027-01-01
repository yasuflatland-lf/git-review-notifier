use super::response::GraphError;
use pr_nudger_domain::time::Timestamp;
use reqwest::header::HeaderMap;

pub(super) fn exhausted(headers: &HeaderMap) -> bool {
    headers
        .get("x-ratelimit-remaining")
        .is_some_and(|v| v == "0")
}

pub(super) fn too_many_requests(headers: &HeaderMap, now: Timestamp) -> Timestamp {
    reset(headers, !exhausted(headers), now)
}

pub(super) fn forbidden(headers: &HeaderMap, body: &str, now: Timestamp) -> Option<Timestamp> {
    let exhausted = exhausted(headers);
    if exhausted || headers.contains_key("retry-after") || mentions_limit(body) {
        let secondary = !exhausted && mentions_secondary(body);
        Some(reset(headers, secondary, now))
    } else {
        None
    }
}

pub(super) fn graphql(
    headers: &HeaderMap,
    has_data: bool,
    errors: &[GraphError],
    now: Timestamp,
) -> Option<Timestamp> {
    let exhausted = exhausted(headers);
    if (exhausted && !has_data && !errors.is_empty())
        || errors.iter().any(|e| {
            matches!(e.kind.as_deref(), Some("RATE_LIMITED" | "RATE_LIMIT"))
                || limit_message(e).is_some_and(mentions_limit)
        })
    {
        let secondary = !exhausted
            && errors
                .iter()
                .filter_map(limit_message)
                .any(mentions_secondary);
        Some(reset(headers, secondary, now))
    } else {
        None
    }
}

fn limit_message(error: &GraphError) -> Option<&str> {
    match error.kind.as_deref() {
        Some("FORBIDDEN" | "NOT_FOUND") => None,
        _ => error.message.as_deref(),
    }
}

fn mentions_limit(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    lower.contains("rate-limit")
        || lower.contains("rate limit")
        || lower.contains("rate_limit")
        || lower.contains("ratelimit")
}

fn mentions_secondary(message: &str) -> bool {
    message.to_ascii_lowercase().contains("secondary")
}

fn reset(headers: &HeaderMap, ignore_reset: bool, now: Timestamp) -> Timestamp {
    let seconds = |name: &str| {
        headers
            .get(name)?
            .to_str()
            .ok()?
            .parse::<i64>()
            .ok()?
            .checked_mul(1000)
    };
    let current = now.millis();
    let reset = seconds("retry-after")
        .map(|delay| current.saturating_add(delay))
        .or_else(|| seconds("x-ratelimit-reset").filter(|_| !ignore_reset))
        .unwrap_or(current + 60_000);
    Timestamp::new(reset)
}
