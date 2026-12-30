use super::{
    GitHubSource,
    response::{Envelope, GraphError},
};
use crate::http_failure::{HttpFailure, classify};
use grn_application::{credentials::SecretToken, errors::SourceError};
use grn_domain::time::Timestamp;
use reqwest::{
    StatusCode,
    header::{HeaderMap, USER_AGENT},
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use url::Url;

pub fn now() -> Timestamp {
    Timestamp::new(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64,
    )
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

fn limited(headers: &HeaderMap, ignore_reset: bool) -> SourceError {
    let seconds = |name: &str| {
        headers
            .get(name)?
            .to_str()
            .ok()?
            .parse::<i64>()
            .ok()?
            .checked_mul(1000)
    };
    let current = now().millis();
    let reset = seconds("retry-after")
        .map(|delay| current.saturating_add(delay))
        .or_else(|| seconds("x-ratelimit-reset").filter(|_| !ignore_reset))
        .unwrap_or(current + 60_000);
    SourceError::RateLimited {
        reset: Timestamp::new(reset),
    }
}

pub(super) fn warn_json(operation: &str, error: &serde_json::Error) {
    tracing::warn!(
        operation,
        line = error.line(),
        column = error.column(),
        category = ?error.classify(),
        "Invalid GitHub JSON"
    );
}

fn limit_message(error: &GraphError) -> Option<&str> {
    match error.kind.as_deref() {
        Some("FORBIDDEN" | "NOT_FOUND") => None,
        _ => error.message.as_deref(),
    }
}

impl GitHubSource {
    pub(super) async fn request<T: DeserializeOwned>(
        &self,
        endpoint: &Url,
        token: &SecretToken,
        query: &str,
        operation: &str,
        variables: Value,
    ) -> Result<(T, Vec<GraphError>), SourceError> {
        let response = self
            .http
            .post(endpoint.clone())
            .header(USER_AGENT, "git-review-notifier")
            .bearer_auth(token.expose())
            .timeout(Duration::from_secs(30))
            .json(&json!({"query":query,"operationName":operation,"variables":variables}))
            .send()
            .await
            .map_err(|error| {
                let failure = classify(&error);
                tracing::warn!(operation, error = %error.without_url(), "GitHub request failed");
                match failure {
                    HttpFailure::Offline => SourceError::Offline,
                    HttpFailure::Unavailable => SourceError::Unavailable,
                }
            })?;
        let status = response.status();
        if !status.is_success() {
            tracing::warn!(operation, status = status.as_u16(), "GitHub request failed");
        }
        if status == StatusCode::UNAUTHORIZED {
            return Err(SourceError::Unauthorized);
        }
        let headers = response.headers().clone();
        let exhausted = headers
            .get("x-ratelimit-remaining")
            .is_some_and(|v| v == "0");
        if status == StatusCode::TOO_MANY_REQUESTS {
            return Err(limited(&headers, !exhausted));
        }
        let body = response.bytes().await.map_err(|error| {
            tracing::warn!(
                operation,
                status = status.as_u16(),
                error = %error.without_url(),
                "GitHub response interrupted"
            );
            SourceError::Unavailable
        })?;
        if status == StatusCode::FORBIDDEN {
            let message = String::from_utf8_lossy(&body);
            if exhausted || headers.contains_key("retry-after") || mentions_limit(&message) {
                let secondary = !exhausted && mentions_secondary(&message);
                return Err(limited(&headers, secondary));
            }
        }
        if !status.is_success() {
            return Err(SourceError::Unavailable);
        }
        let invalid = |error| {
            warn_json(operation, &error);
            SourceError::Unavailable
        };
        let Envelope { data, errors } = serde_json::from_slice(&body).map_err(invalid)?;
        let cost = data.as_ref().and_then(|d| d["rateLimit"]["cost"].as_u64());
        if let Some(cost) = cost {
            tracing::debug!(operation, cost, "GitHub GraphQL query");
        }
        for error in &errors {
            tracing::warn!(
                operation,
                error_type = error.kind.as_deref().unwrap_or("unknown"),
                "GitHub GraphQL error"
            );
        }
        if (exhausted && data.is_none() && !errors.is_empty())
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
            return Err(limited(&headers, secondary));
        }
        let data = data.ok_or_else(|| super::unavailable(operation, "missing data"))?;
        Ok((serde_json::from_value(data).map_err(invalid)?, errors))
    }
}
