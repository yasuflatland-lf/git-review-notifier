use super::{
    GitHubSource,
    response::{Envelope, GraphError},
};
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

fn limited(headers: &HeaderMap, secondary: bool) -> SourceError {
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
        .or_else(|| seconds("x-ratelimit-reset").filter(|_| !secondary))
        .unwrap_or(current + 60_000);
    SourceError::RateLimited {
        reset: Timestamp::new(reset),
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
            .map_err(|_| SourceError::Offline)?;
        let status = response.status();
        if status == StatusCode::UNAUTHORIZED {
            return Err(SourceError::Unauthorized);
        }
        let headers = response.headers().clone();
        let exhausted = headers
            .get("x-ratelimit-remaining")
            .is_some_and(|v| v == "0");
        let body = response.bytes().await.map_err(|_| SourceError::Offline)?;
        if matches!(
            status,
            StatusCode::FORBIDDEN | StatusCode::TOO_MANY_REQUESTS
        ) {
            let message = String::from_utf8_lossy(&body);
            if exhausted || headers.contains_key("retry-after") || mentions_limit(&message) {
                let secondary = !exhausted && mentions_secondary(&message);
                return Err(limited(&headers, secondary));
            }
        }
        if !status.is_success() {
            return Err(SourceError::Unavailable);
        }
        let Envelope { data, errors } =
            serde_json::from_slice(&body).map_err(|_| SourceError::Unavailable)?;
        let cost = data.as_ref().and_then(|d| d["rateLimit"]["cost"].as_u64());
        if let Some(cost) = cost {
            tracing::debug!(cost, "GitHub GraphQL query");
        }
        if (!errors.is_empty() && exhausted)
            || errors.iter().any(|e| {
                matches!(e.kind.as_deref(), Some("RATE_LIMITED" | "RATE_LIMIT"))
                    || e.message.as_deref().is_some_and(mentions_limit)
            })
        {
            let secondary = !exhausted
                && errors
                    .iter()
                    .any(|e| e.message.as_deref().is_some_and(mentions_secondary));
            return Err(limited(&headers, secondary));
        }
        let data = serde_json::from_value(data.ok_or(SourceError::Unavailable)?)
            .map_err(|_| SourceError::Unavailable)?;
        Ok((data, errors))
    }
}
