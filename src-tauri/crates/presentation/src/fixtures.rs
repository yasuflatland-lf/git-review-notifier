use crate::state::AppState;
use pr_nudger_application::{
    credentials::{
        Credentials, DeviceLogin, LoginMethod, LoginPoll, SecretToken, TokenOwner, TokenScope,
    },
    errors::SourceError,
    fetched::Fetched,
    session::{Session, SignedIn},
    testing::Doubles,
};
use pr_nudger_domain::{
    identity::{Account, Actor, ActorKind, Host, Login, PullRequestRef, RepositoryName, Viewer},
    language::{Locale, ShippedLocales},
    open_target::OpenTarget,
    pull_request::{
        CheckRollup, ConflictState, MergeInputs, MergeState, PullRequestSnapshot,
        ReviewRequestTarget, Snapshot,
    },
    settings::{AccessScope, Settings},
    time::Timestamp,
};
use std::{sync::Arc, time::Duration};
use tokio::sync::mpsc;

pub(crate) fn account() -> Account {
    Account::new(Host::new("github.com").unwrap(), Login::new("me").unwrap())
}

pub(crate) fn repository() -> RepositoryName {
    RepositoryName::new("acme".into(), "api".into()).unwrap()
}

pub(crate) fn fetched(ms: i64, requests: Vec<PullRequestSnapshot>) -> Fetched {
    Fetched {
        departed: Vec::new(),
        snapshot: Snapshot::new(Timestamp::new(ms), Viewer::new(account()), requests).unwrap(),
        truncated: false,
    }
}

pub(crate) fn restored(locales: ShippedLocales, settings: Settings) -> Session {
    Session::restored(
        locales,
        SignedIn::new(settings, None, AccessScope::PrivateIncluded, None),
    )
}

pub(crate) fn setup() -> (Doubles, Arc<AppState>, mpsc::UnboundedReceiver<u64>) {
    let (doubles, state, runs) = setup_unscripted();
    doubles.authentication.check_token.push(Ok(token_owner()));
    (doubles, state, runs)
}

pub(crate) fn setup_unscripted() -> (Doubles, Arc<AppState>, mpsc::UnboundedReceiver<u64>) {
    let doubles = Doubles::default();
    let session = Session::new(ShippedLocales::new(vec!["en".into(), "ja".into()]).unwrap());
    let locale = Locale::new("en", session.shipped_locales()).unwrap();
    let (state, runs) = AppState::new(doubles.ports(), session, &locale);
    (doubles, state, runs)
}

pub(crate) fn review_request() -> PullRequestSnapshot {
    let host = account().host().clone();
    let target = OpenTarget::new("https://github.com/acme/api/pull/1", &host).unwrap();
    PullRequestSnapshot::new(
        PullRequestRef::new(host, repository(), 1).unwrap(),
        "🚀 OPS-17".into(),
        target,
        Actor::new(Login::new("kai").unwrap(), ActorKind::Human, String::new()),
        false,
        Timestamp::new(40_000),
        MergeInputs::new(
            ConflictState::Mergeable,
            MergeState::Clean,
            None,
            CheckRollup::Passing,
        ),
    )
    .with_reviews(vec![ReviewRequestTarget::Me], vec![])
}

pub(crate) fn token_owner() -> TokenOwner {
    TokenOwner {
        login: account().login().clone(),
        avatar_url: String::new(),
        scope: TokenScope::Granted(AccessScope::PublicOnly),
    }
}

pub(crate) fn token() -> SecretToken {
    SecretToken::new("test".into())
}

pub(crate) fn granted() -> LoginPoll {
    LoginPoll::Granted(Credentials {
        access_token: token(),
        refresh_token: None,
        expires_at: None,
        scope: AccessScope::PublicOnly,
        method: LoginMethod::DeviceFlow,
    })
}

pub(crate) fn device(interval: u64) -> DeviceLogin {
    DeviceLogin {
        user_code: "ABCD-EFGH".into(),
        device_code: token(),
        verification: OpenTarget::new("https://github.com/login/device", account().host()).unwrap(),
        expires_at: Timestamp::new(900_000),
        interval: Duration::from_secs(interval),
    }
}

#[derive(Default)]
pub(crate) struct GatedSource {
    pub(crate) started: tokio::sync::Notify,
    pub(crate) release: tokio::sync::Notify,
}

#[async_trait::async_trait]
impl pr_nudger_application::ports::PullRequestSource for GatedSource {
    async fn fetch(
        &self,
        _: &Account,
        _: &SecretToken,
        previous: Option<&Snapshot>,
    ) -> Result<Fetched, SourceError> {
        if previous.is_none() {
            return Ok(fetched(0, vec![]));
        }
        self.started.notify_one();
        self.release.notified().await;
        Ok(fetched(60_000, vec![review_request()]))
    }
}
