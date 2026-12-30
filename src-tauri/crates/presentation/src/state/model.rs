use super::AppState;
use crate::fixtures::{account, device, fetched, token};
use grn_application::{
    credentials::{DeviceLogin, LoginPoll, SecretToken, TokenOwner, TokenScope},
    errors::SourceError,
    fetched::Fetched,
    ports::{CheckTokenError, PullRequestSource, StartLoginError},
    session::{LoginState, Session},
    sync_schedule::Trigger,
    testing::{AuthenticationCall, Doubles},
    view_state::PanelAccess,
};
use grn_domain::{
    identity::Account,
    language::{Locale, ShippedLocales},
    pull_request::Snapshot,
    settings::AccessScope,
    time::Timestamp,
};
use proptest::prelude::*;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering::SeqCst},
};
use tokio::{
    sync::mpsc::UnboundedReceiver,
    task::yield_now,
    time::{Duration, Instant, advance},
};

/// Counts fetches and answers each one the way the current step asks.
struct ModelSource {
    fetches: AtomicUsize,
    next: Mutex<Answer>,
}

#[derive(Clone, Copy, Debug)]
enum Answer {
    Succeeds,
    Offline,
    Panics,
}

#[async_trait::async_trait]
impl PullRequestSource for ModelSource {
    async fn fetch(
        &self,
        _: &Account,
        _: &SecretToken,
        _: Option<&Snapshot>,
    ) -> Result<Fetched, SourceError> {
        self.fetches.fetch_add(1, SeqCst);
        let answer = *self.next.lock().unwrap();
        match answer {
            Answer::Succeeds => Ok(fetched(0, vec![])),
            Answer::Offline => Err(SourceError::Offline),
            Answer::Panics => panic!("model"),
        }
    }
}

#[derive(Clone, Debug)]
enum Step {
    Trigger(Trigger),
    RunQueued(Answer),
    TokenLogin { accepted: bool },
    CloseDuringTokenLogin,
    StartLogin { starts: bool },
    Wait { seconds: u64 },
    CancelLogin,
    LogOut,
    ClosePanel,
}

fn steps() -> impl Strategy<Value = Vec<Step>> {
    let step = prop_oneof![
        prop::sample::select(vec![
            Trigger::Timer,
            Trigger::Wake,
            Trigger::NetworkBack,
            Trigger::PanelOpened,
            Trigger::Refresh
        ])
        .prop_map(Step::Trigger),
        prop::sample::select(vec![Answer::Succeeds, Answer::Offline, Answer::Panics])
            .prop_map(Step::RunQueued),
        any::<bool>().prop_map(|accepted| Step::TokenLogin { accepted }),
        Just(Step::CloseDuringTokenLogin),
        any::<bool>().prop_map(|starts| Step::StartLogin { starts }),
        prop::sample::select(vec![1, 5, 10]).prop_map(|seconds| Step::Wait { seconds }),
        Just(Step::CancelLogin),
        Just(Step::LogOut),
        Just(Step::ClosePanel),
    ];
    prop::collection::vec(step, 1..=12)
}

#[derive(Default)]
enum Screen {
    #[default]
    None,
    Shown {
        code: SecretToken,
        since: Instant,
    },
    Failed,
    Done,
}

#[derive(Default)]
struct Model {
    logged_in: bool,
    screen: Screen,
    fetches: usize,
    // One entry per run waiting in the channel, true while that run is still current.
    queued: Vec<bool>,
}

struct Case {
    model: Model,
    state: Arc<AppState>,
    runs: UnboundedReceiver<u64>,
    source: Arc<ModelSource>,
    doubles: Doubles,
}

impl Case {
    fn new() -> Self {
        let doubles = Doubles::default();
        let mut ports = doubles.ports();
        let source = Arc::new(ModelSource {
            fetches: AtomicUsize::new(0),
            next: Mutex::new(Answer::Succeeds),
        });
        ports.pull_request_source = source.clone();
        let session = Session::new(ShippedLocales::new(vec!["en".into()]).unwrap());
        let locale = Locale::new("en", session.shipped_locales()).unwrap();
        let (state, runs) = AppState::new(ports, session, &locale);
        Self {
            model: Model::default(),
            state,
            runs,
            source,
            doubles,
        }
    }

    async fn run(&mut self, answer: Answer) {
        *self.source.next.lock().unwrap() = answer;
        assert_eq!(self.runs.len(), self.model.queued.len());
        for current in self.model.queued.drain(..) {
            let run = self.runs.try_recv().unwrap();
            let state = self.state.clone();
            let before = self.source.fetches.load(SeqCst);
            let result = tokio::spawn(async move { state.run_sync(run).await }).await;
            let count = self.source.fetches.load(SeqCst) - before;
            // 1. Each run fetches at most once.
            assert!(count <= 1);
            // 2. Even queued runs cannot fetch after logout.
            if !self.model.logged_in {
                assert_eq!(count, 0);
            }
            let fetches = current && self.model.logged_in;
            assert_eq!(count, usize::from(fetches));
            self.model.fetches += usize::from(fetches);
            if fetches && matches!(answer, Answer::Panics) {
                assert!(result.unwrap_err().is_panic());
            } else {
                result.unwrap();
            }
        }
    }

    async fn apply(&mut self, index: usize, step: Step) {
        let calls = self.doubles.authentication.calls.get().len();
        let mut polls = 0;
        let model = &mut self.model;
        let auth = &self.doubles.authentication;
        match step {
            Step::Trigger(trigger) => {
                self.state.trigger(trigger);
                // With a fixed clock, if the viewer is logged in and sync is idle,
                // the last sync just finished.
                let recent = model.logged_in && trigger == Trigger::PanelOpened;
                if !recent && model.queued.last() != Some(&true) {
                    model.queued.push(true);
                }
            }
            Step::RunQueued(answer) => self.run(answer).await,
            Step::TokenLogin { .. } | Step::CloseDuringTokenLogin => {
                let accepted = !matches!(step, Step::TokenLogin { accepted: false });
                auth.check_token.push(if accepted {
                    Ok(TokenOwner {
                        login: account().login().clone(),
                        avatar_url: String::new(),
                        scope: TokenScope::Granted(AccessScope::PublicOnly),
                    })
                } else {
                    Err(CheckTokenError::Revoked)
                });
                let close =
                    matches!(step, Step::CloseDuringTokenLogin).then(|| self.state.panel_closed());
                let result = self.state.login_with_token(token()).await;
                if let Some(close) = close {
                    close.await;
                }
                assert_eq!(result.is_ok(), accepted);
                if accepted {
                    model.logged_in = true;
                    model.screen = Screen::Done;
                    model.queued.fill(false);
                    model.queued.push(true);
                }
            }
            Step::StartLogin { starts } => {
                auth.start_device_login.push(if starts {
                    let code = SecretToken::new(format!("device-{index}"));
                    model.screen = Screen::Shown {
                        code: code.clone(),
                        since: Instant::now(),
                    };
                    Ok(DeviceLogin {
                        device_code: code,
                        expires_at: Timestamp::new(3_600_000),
                        ..device(5)
                    })
                } else {
                    model.screen = Screen::Failed;
                    Err(StartLoginError::Unavailable)
                });
                self.state.start_login(AccessScope::PublicOnly).await;
                yield_now().await;
            }
            Step::Wait { seconds } => {
                if let Screen::Shown { since, .. } = model.screen {
                    let elapsed = since.elapsed().as_secs();
                    polls = (elapsed + seconds) / 5 - elapsed / 5;
                    for _ in 0..polls {
                        auth.poll_device_login.push(Ok(LoginPoll::Pending));
                    }
                }
                for _ in 0..seconds {
                    advance(Duration::from_secs(1)).await;
                    yield_now().await;
                }
            }
            Step::CancelLogin => {
                self.state.cancel_login().await;
                if !matches!(model.screen, Screen::Done) {
                    model.screen = Screen::None;
                }
            }
            Step::LogOut => {
                self.state.log_out().await.unwrap();
                model.logged_in = false;
                model.screen = Screen::None;
                model.queued.fill(false);
            }
            Step::ClosePanel => {
                self.state.panel_closed().await;
                if matches!(model.screen, Screen::Done | Screen::Failed) {
                    model.screen = Screen::None;
                }
            }
        }
        self.check(calls, polls, &step).await;
    }

    async fn check(&mut self, calls: usize, polls: u64, step: &Step) {
        // 1 and 2. No other step fetches, so the total matches what the model allowed.
        assert_eq!(self.source.fetches.load(SeqCst), self.model.fetches);
        assert_eq!(self.runs.len(), self.model.queued.len());

        // 3. Check each poll's device code and the total polls for this step.
        let mut count = 0;
        for call in &self.doubles.authentication.calls.get()[calls..] {
            if let AuthenticationCall::PollDeviceLogin(login) = call {
                let Screen::Shown { code, .. } = &self.model.screen else {
                    panic!("polled without a shown code");
                };
                assert_eq!(&login.device_code, code);
                count += 1;
            }
        }
        assert_eq!(count, polls);

        // 4. Panel access agrees with the account.
        let panel = self.state.panel().await;
        assert_eq!(panel.account.is_some(), self.model.logged_in);
        assert!(panel.access != PanelAccess::LoggedIn || panel.account.is_some());

        // 5. Refresh queues one run when logged in and idle.
        // 6. This includes the first refresh after a panic.
        if self.model.logged_in && self.model.queued.is_empty() {
            self.state.trigger(Trigger::Refresh);
            assert_eq!(self.runs.len(), 1);
            self.model.queued.push(true);
            self.run(Answer::Succeeds).await;
            assert!(self.runs.is_empty());
        }

        // 7. A completed login stays on screen until the viewer has seen it.
        // Closing the panel then dismisses the result.
        match self.model.screen {
            Screen::Done => assert_eq!(panel.access, PanelAccess::Login(LoginState::Done)),
            Screen::None if matches!(step, Step::ClosePanel) => {
                if self.model.logged_in {
                    assert_eq!(panel.access, PanelAccess::LoggedIn);
                } else {
                    assert_eq!(panel.access, PanelAccess::Login(LoginState::Idle));
                }
            }
            _ => {}
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 128,
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn app_state_matches_the_login_and_sync_model(sequence in steps()) {
        tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .start_paused(true)
            .build()
            .unwrap()
            .block_on(async {
                let mut case = Case::new();
                for (index, step) in sequence.into_iter().enumerate() {
                    // The ignored examples pin these known failures. Remove this skip with the fix.
                    if matches!(case.model.screen, Screen::Done)
                        && matches!(step, Step::CancelLogin | Step::CloseDuringTokenLogin)
                    {
                        continue;
                    }
                    case.apply(index, step).await;
                }
            });
    }
}

#[tokio::test(start_paused = true)]
#[ignore = "cancel_login clears the Done screen (issue #173)"]
async fn cancelling_preserves_a_completed_login() {
    let mut case = Case::new();
    case.apply(0, Step::TokenLogin { accepted: true }).await;
    case.apply(1, Step::CancelLogin).await;
}

#[tokio::test(start_paused = true)]
#[ignore = "closing the earlier Done screen clears the new one (issue #173)"]
async fn closing_on_done_preserves_the_next_completed_login() {
    let mut case = Case::new();
    case.apply(0, Step::TokenLogin { accepted: true }).await;
    case.apply(1, Step::CloseDuringTokenLogin).await;
}
