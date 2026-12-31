use super::{
    GitHubSource, rate_limit,
    response::{Envelope, GraphError},
};
use crate::http_failure::{HttpFailure, classify};
use grn_application::{credentials::SecretToken, errors::SourceError};
use reqwest::{
    StatusCode,
    header::{HeaderMap, USER_AGENT},
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::time::Duration;
use url::Url;

pub(super) fn warn_json(operation: &str, error: &serde_json::Error) {
    tracing::warn!(
        operation,
        line = error.line(),
        column = error.column(),
        category = ?error.classify(),
        "Invalid GitHub JSON"
    );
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
        let (status, headers, body) = self
            .send(endpoint, token, query, operation, variables)
            .await?;
        if status == StatusCode::FORBIDDEN {
            let message = String::from_utf8_lossy(body.as_ref());
            if let Some(reset) = rate_limit::forbidden(&headers, &message, self.now()) {
                return Err(SourceError::RateLimited { reset });
            }
        }
        if !status.is_success() {
            return Err(SourceError::Unavailable);
        }
        let Envelope { data, errors } = decode(body.as_ref(), operation)?;
        if let Some(reset) = rate_limit::graphql(&headers, data.is_some(), &errors, self.now()) {
            return Err(SourceError::RateLimited { reset });
        }
        let data = data.ok_or_else(|| super::unavailable(operation, "missing data"))?;
        let result = serde_json::from_value(data).map_err(|error| {
            warn_json(operation, &error);
            SourceError::Unavailable
        })?;
        Ok((result, errors))
    }

    async fn send(
        &self,
        endpoint: &Url,
        token: &SecretToken,
        query: &str,
        operation: &str,
        variables: Value,
    ) -> Result<(StatusCode, HeaderMap, impl AsRef<[u8]>), SourceError> {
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
        if status == StatusCode::TOO_MANY_REQUESTS {
            let reset = rate_limit::too_many_requests(&headers, self.now());
            return Err(SourceError::RateLimited { reset });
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
        Ok((status, headers, body))
    }
}

fn decode(body: &[u8], operation: &str) -> Result<Envelope, SourceError> {
    let invalid = |error| {
        warn_json(operation, &error);
        SourceError::Unavailable
    };
    let Envelope { data, errors } = serde_json::from_slice(body).map_err(invalid)?;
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
    Ok(Envelope { data, errors })
}
