#![allow(dead_code)]

use grn_domain::{
    identity::{Host, Login, PullRequestRef, RepositoryName},
    time::Timestamp,
};
use proptest::{prelude::*, sample::select};

pub fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: None,
        ..ProptestConfig::default()
    }
}

pub fn text() -> impl Strategy<Value = String> {
    "[aB1 \t/#éİσς日]{0,12}"
}

pub fn word() -> impl Strategy<Value = String> {
    "[aB1/#éİσς日]{1,4}"
}

pub fn host() -> Host {
    Host::new("github.com").unwrap()
}

pub fn login() -> impl Strategy<Value = Login> {
    select(vec!["mika", "ken", "sora", "ci[bot]"]).prop_map(|name| Login::new(name).unwrap())
}

pub fn repository_name() -> impl Strategy<Value = RepositoryName> {
    (
        select(vec!["acme", "Acme"]),
        select(vec!["api", "web", "docs"]),
    )
        .prop_map(|(owner, name)| RepositoryName::new(owner.into(), name.into()).unwrap())
}

pub fn pull_request_ref() -> impl Strategy<Value = PullRequestRef> {
    (repository_name(), 1u32..=6)
        .prop_map(|(repo, number)| PullRequestRef::new(host(), repo, number).unwrap())
}

pub fn timestamp() -> impl Strategy<Value = Timestamp> {
    (0i64..=1_000_000).prop_map(Timestamp::new)
}
