use super::response::Author;
use pr_nudger_domain::{
    identity::{Actor, ActorKind, Host, Login, PullRequestRef, RepositoryName},
    pull_request::StatusState,
    time::Timestamp,
};
use serde_json::Value;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

// Only static diagnostics and domain validation errors may reach the log.
pub(super) type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

pub(super) fn reference(node: &Value, host: &Host) -> Result<PullRequestRef> {
    let repo = &node["repository"];
    let name = RepositoryName::new(
        repo["owner"]["login"]
            .as_str()
            .ok_or("missing owner")?
            .into(),
        repo["name"].as_str().ok_or("missing repository")?.into(),
    )?;
    let number = node["number"]
        .as_u64()
        .and_then(|n| n.try_into().ok())
        .ok_or("invalid pull request number")?;
    Ok(PullRequestRef::new(host.clone(), name, number)?)
}

pub(super) fn timestamp(value: &str) -> Result<Timestamp> {
    let date = OffsetDateTime::parse(value, &Rfc3339).map_err(|_| "invalid timestamp")?;
    Ok(Timestamp::new(
        date.unix_timestamp_nanos().div_euclid(1_000_000) as i64,
    ))
}

pub(super) fn actor(author: Author) -> Result<Actor> {
    build_actor(&author.kind, &author.login, author.avatar_url)
}

pub(super) fn build_actor(kind: &str, login: &str, avatar: String) -> Result<Actor> {
    let kind = if kind == "Bot" {
        ActorKind::Bot
    } else {
        ActorKind::Human
    };
    Ok(Actor::new(Login::new(login)?, kind, avatar))
}

pub(super) fn status(value: &str) -> Result<StatusState> {
    Ok(match value {
        "ERROR" => StatusState::Error,
        "EXPECTED" => StatusState::Expected,
        "FAILURE" => StatusState::Failure,
        "PENDING" => StatusState::Pending,
        "SUCCESS" => StatusState::Success,
        _ => return Err("unknown status state".into()),
    })
}
