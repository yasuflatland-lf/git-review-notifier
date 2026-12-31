use crate::{panel_window, settings_window};
use grn_application::{
    build_display, change_language, collapse, credentials::SecretToken, list_repositories, login,
    mute_repository, open_target, preview_pattern, settings, switch_view, sync_schedule::Trigger,
    update_patterns,
};
use grn_domain::{error::ValueError, identity::Login};
use grn_presentation::{ipc::dto::*, state::AppState};
use std::sync::Arc;
use tauri::State;

pub(crate) fn register<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.invoke_handler(tauri::generate_handler![
        panel_state,
        set_view,
        set_search_query,
        set_collapsed,
        refresh,
        open_target,
        panel_closed,
        resize_panel,
        open_settings,
        permission_choices,
        start_login,
        cancel_login,
        login_with_token,
        log_out,
        settings_state,
        repositories,
        set_repository_muted,
        set_bot_trusted,
        set_language,
        set_launch_at_login,
        set_shortcut,
        save_patterns,
        preview_pattern
    ])
}

#[tauri::command]
async fn panel_state(state: State<'_, Arc<AppState>>) -> Result<PanelStateDto, CommandErrorDto> {
    Ok((&state.panel().await).into())
}

#[tauri::command]
async fn refresh(state: State<'_, Arc<AppState>>) -> Result<(), CommandErrorDto> {
    state.trigger(Trigger::Refresh);
    Ok(())
}

#[tauri::command]
async fn open_target(state: State<'_, Arc<AppState>>, url: String) -> Result<(), CommandErrorDto> {
    let session = state.session.lock().await;
    open_target::open_target(&state.ports, &session, &url)
        .await
        .map_err(|_| CommandErrorDto::InvalidInput)
}

#[tauri::command]
fn panel_closed<R: tauri::Runtime>(app: tauri::AppHandle<R>) -> Result<(), CommandErrorDto> {
    panel_window::hide_panel(&app).map_err(|_| CommandErrorDto::WindowFailed)
}

#[tauri::command]
fn resize_panel<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    height: f64,
) -> Result<(), CommandErrorDto> {
    panel_window::resize_panel(&app, height).map_err(|error| {
        tracing::warn!(%error, "Could not resize panel");
        CommandErrorDto::WindowFailed
    })
}

#[tauri::command]
async fn open_settings<R: tauri::Runtime>(app: tauri::AppHandle<R>) -> Result<(), CommandErrorDto> {
    settings_window::open_settings(&app).await.map_err(|error| {
        tracing::warn!(%error, "Could not open settings");
        CommandErrorDto::WindowFailed
    })
}

#[tauri::command]
async fn permission_choices(
    state: State<'_, Arc<AppState>>,
) -> Result<Vec<PermissionChoiceDto>, CommandErrorDto> {
    let session = state.session.lock().await;
    let choices = login::permission_choices(&state.ports, &session).await;
    Ok(choices.iter().map(Into::into).collect())
}

#[tauri::command]
async fn start_login<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    window: tauri::Window<R>,
    state: State<'_, Arc<AppState>>,
    scope: AccessScopeDto,
) -> Result<(), CommandErrorDto> {
    state.start_login(scope.into()).await;
    if window.label() != panel_window::LABEL
        && let Err(error) = panel_window::show_panel(&app)
    {
        tracing::warn!(%error, "Could not show the login panel");
    }
    Ok(())
}

#[tauri::command]
async fn cancel_login(state: State<'_, Arc<AppState>>) -> Result<(), CommandErrorDto> {
    state.cancel_login().await;
    Ok(())
}

#[tauri::command]
async fn log_out(state: State<'_, Arc<AppState>>) -> Result<(), CommandErrorDto> {
    state.log_out().await.map_err(|error| {
        tracing::warn!(%error, "Could not log out");
        CommandErrorDto::SystemFailed
    })
}

#[tauri::command]
async fn login_with_token(
    state: State<'_, Arc<AppState>>,
    token: String,
) -> Result<(), LoginErrorDto> {
    state
        .login_with_token(SecretToken::new(token))
        .await
        .map_err(Into::into)
}

#[tauri::command]
async fn settings_state(
    state: State<'_, Arc<AppState>>,
) -> Result<SettingsStateDto, CommandErrorDto> {
    state
        .settings_state()
        .await
        .as_ref()
        .map(Into::into)
        .ok_or(CommandErrorDto::LoggedOut)
}

#[tauri::command]
async fn repositories(
    state: State<'_, Arc<AppState>>,
    query: String,
) -> Result<RepositoryListDto, CommandErrorDto> {
    let session = state.session.lock().await;
    let entries = list_repositories::repositories(&session, &query)
        .into_iter()
        .map(Into::into)
        .collect();
    Ok(RepositoryListDto { entries })
}

#[tauri::command]
async fn preview_pattern(
    state: State<'_, Arc<AppState>>,
    source: String,
) -> Result<PatternPreviewDto, CommandErrorDto> {
    let session = state.session.lock().await;
    Ok((&preview_pattern::preview(&session, &source)).into())
}

#[tauri::command]
async fn set_view(state: State<'_, Arc<AppState>>, view: ViewDto) -> Result<(), CommandErrorDto> {
    let mut session = state.session.lock().await;
    switch_view::set_view(&state.ports, &mut session, view.into()).await;
    Ok(())
}

#[tauri::command]
async fn set_search_query(
    state: State<'_, Arc<AppState>>,
    query: String,
) -> Result<(), CommandErrorDto> {
    let mut session = state.session.lock().await;
    build_display::set_query(&state.ports, &mut session, &query).await;
    Ok(())
}

#[tauri::command]
async fn set_collapsed(
    state: State<'_, Arc<AppState>>,
    key: CollapseKeyDto,
    collapsed: bool,
) -> Result<(), CommandErrorDto> {
    let mut session = state.session.lock().await;
    collapse::set_collapsed(&state.ports, &mut session, key.try_into()?, collapsed).await;
    Ok(())
}

#[tauri::command]
async fn set_repository_muted(
    state: State<'_, Arc<AppState>>,
    repository: RepositoryNameDto,
    muted: bool,
) -> Result<(), CommandErrorDto> {
    let mut session = state.session.lock().await;
    mute_repository::set_muted(&state.ports, &mut session, repository.try_into()?, muted).await;
    Ok(())
}

#[tauri::command]
async fn set_bot_trusted(
    state: State<'_, Arc<AppState>>,
    login: String,
    trusted: bool,
) -> Result<(), CommandErrorDto> {
    let mut session = state.session.lock().await;
    let login = Login::new(&login).map_err(ValueError::from)?;
    settings::set_bot_trusted(&state.ports, &mut session, login, trusted).await;
    Ok(())
}

#[tauri::command]
async fn set_language(
    state: State<'_, Arc<AppState>>,
    preference: LanguagePreferenceDto,
) -> Result<(), CommandErrorDto> {
    let mut session = state.session.lock().await;
    let preference = preference.resolve(session.shipped_locales())?;
    change_language::set_language(&state.ports, &mut session, preference).await;
    Ok(())
}

#[tauri::command]
async fn set_launch_at_login(
    state: State<'_, Arc<AppState>>,
    enabled: bool,
) -> Result<(), CommandErrorDto> {
    let mut session = state.session.lock().await;
    settings::set_launch_at_login(&state.ports, &mut session, enabled)
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Could not set launch at login");
            CommandErrorDto::SystemFailed
        })
}

#[tauri::command]
async fn set_shortcut(
    state: State<'_, Arc<AppState>>,
    keys: KeyPressDto,
) -> Result<(), ShortcutErrorDto> {
    let mut session = state.session.lock().await;
    settings::set_shortcut(&state.ports, &mut session, keys.try_into()?)
        .await
        .map_err(|error| (&error).into())
}

#[tauri::command]
async fn save_patterns(
    state: State<'_, Arc<AppState>>,
    patterns: Vec<PatternRuleDto>,
) -> Result<(), PatternErrorDto> {
    let mut session = state.session.lock().await;
    update_patterns::save_patterns(
        &state.ports,
        &mut session,
        patterns.into_iter().map(Into::into).collect(),
    )
    .await
    .map_err(Into::into)
}

#[cfg(test)]
mod tests {
    use crate::{panel_window, settings_window};
    use serde_json::json;
    use tauri::{ipc::CallbackFn, test, webview::InvokeRequest};

    #[test]
    fn start_login_opens_the_panel_only_from_settings() {
        use crate::shell::ShellActions;
        use grn_application::{ports::StartLoginError, session::Session, testing::Doubles};
        use grn_domain::language::Locale;
        use std::sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        };

        #[derive(Default)]
        struct Recorder(AtomicBool);
        impl ShellActions for Recorder {
            fn panel_opened(&self) {
                self.0.store(true, Ordering::SeqCst);
            }
            fn panel_closed(&self) {
                unreachable!()
            }
            fn refresh(&self) {
                unreachable!()
            }
            fn quit(&self) {
                unreachable!()
            }
        }

        let doubles = Doubles::default();
        for _ in 0..2 {
            doubles
                .authentication
                .start_device_login
                .push(Err(StartLoginError::NotConfigured));
        }
        let session =
            Session::new(grn_domain::language::ShippedLocales::new(vec!["en".into()]).unwrap());
        let locale = Locale::new("en", session.shipped_locales()).unwrap();
        let (state, _runs) = super::AppState::new(doubles.ports(), session, &locale);
        let opened = Arc::new(Recorder::default());
        let app = super::register(test::mock_builder())
            .plugin(tauri_plugin_positioner::init())
            .manage(state)
            .manage(panel_window::PanelOpen::default())
            .manage(opened.clone() as Arc<dyn ShellActions>)
            .build(test::mock_context(test::noop_assets()))
            .unwrap();
        let panel = tauri::WebviewWindowBuilder::new(&app, panel_window::LABEL, Default::default())
            .visible(false)
            .build()
            .unwrap();
        let settings =
            tauri::WebviewWindowBuilder::new(&app, settings_window::LABEL, Default::default())
                .build()
                .unwrap();
        invoke(&panel, "start_login", json!({"scope":"publicOnly"})).unwrap();
        assert!(!opened.0.load(Ordering::SeqCst));
        invoke(&settings, "start_login", json!({"scope":"publicOnly"})).unwrap();
        assert!(opened.0.load(Ordering::SeqCst));
    }

    #[test]
    fn accepts_client_calls() {
        use grn_application::{
            credentials::{TokenOwner, TokenScope},
            ports::StartLoginError,
            session::Session,
            testing::Doubles,
        };
        use grn_domain::{
            attention::AttentionCategory,
            grouping::{GroupKey, PatternKind, PatternRule},
            identity::{Login, RepositoryName},
            language::{Locale, ShippedLocales},
            search::SearchQuery,
            section::SectionKey,
            settings::{AccessScope, CollapseKey, View},
        };
        let doubles = Doubles::default();
        doubles
            .authentication
            .start_device_login
            .push(Err(StartLoginError::NotConfigured));
        doubles.authentication.check_token.push(Ok(TokenOwner {
            login: Login::new("me").unwrap(),
            avatar_url: String::new(),
            scope: TokenScope::Granted(AccessScope::PublicOnly),
        }));
        let session = Session::new(ShippedLocales::new(vec!["en".into(), "ja".into()]).unwrap());
        let locale = Locale::new("en", session.shipped_locales()).unwrap();
        let (state, mut runs) = super::AppState::new(doubles.ports(), session, &locale);
        let app = super::register(test::mock_builder())
            .manage(state.clone())
            .manage(panel_window::PanelOpen::default())
            .build(test::mock_context(test::noop_assets()))
            .unwrap();
        let webview =
            tauri::WebviewWindowBuilder::new(&app, panel_window::LABEL, Default::default())
                .build()
                .unwrap();
        let bot = Login::new("codecov[bot]").unwrap();
        for (cmd, body) in [
            ("panel_state", json!({})),
            ("refresh", json!({})),
            ("open_target", json!({"url":"https://github.com/"})),
            ("panel_closed", json!({})),
            ("permission_choices", json!({})),
            ("start_login", json!({"scope":"publicOnly"})),
            ("cancel_login", json!({})),
            ("login_with_token", json!({"token":"test"})),
            ("set_view", json!({"view":"byRepository"})),
            (
                "set_collapsed",
                json!({"key":{"kind":"group","section":{"kind":"category","category":"review"},"group":"PLA-482"},"collapsed":true}),
            ),
            ("set_search_query", json!({"query":"retry"})),
            ("settings_state", json!({})),
            ("repositories", json!({"query":"api"})),
            (
                "set_repository_muted",
                json!({"repository":{"owner":"acme","name":"api"},"muted":true}),
            ),
            (
                "set_bot_trusted",
                json!({"login":"codecov[bot]","trusted":true}),
            ),
            (
                "set_language",
                json!({"preference":{"kind":"explicit","locale":"ja"}}),
            ),
            ("set_launch_at_login", json!({"enabled":false})),
            (
                "set_shortcut",
                json!({"keys":{"modifiers":["control"],"code":"KeyK"}}),
            ),
            (
                "save_patterns",
                json!({"patterns":[{"kind":"fillInTemplate","source":"PLA-{id}","enabled":true}]}),
            ),
            ("preview_pattern", json!({"source":"PLA-{id}"})),
        ] {
            if cmd == "set_bot_trusted" {
                state
                    .session
                    .blocking_lock()
                    .signed_in_mut()
                    .unwrap()
                    .settings_mut()
                    .record_bot(bot.clone());
            }
            let response = invoke(&webview, cmd, body);
            assert_eq!(response.err(), None, "{cmd}");
        }
        {
            let session = state.session.blocking_lock();
            let settings = session.signed_in().unwrap().settings();
            let repository = RepositoryName::new("acme".into(), "api".into()).unwrap();
            assert!(
                settings
                    .muted_repositories()
                    .repositories()
                    .contains(&(settings.account().host().clone(), repository))
            );
            assert_eq!(settings.known_bots().bots().get(&bot), Some(&true));
            assert!(
                settings
                    .collapse_state()
                    .keys()
                    .contains(&CollapseKey::Group(
                        SectionKey::Category(AttentionCategory::Review),
                        GroupKey::new("PLA-482".into()).unwrap()
                    ))
            );
            assert_eq!(settings.view(), View::ByRepository);
            assert_eq!(
                session.signed_in().unwrap().query(),
                &SearchQuery::parse("retry")
            );
            assert_eq!(
                settings.patterns(),
                &[PatternRule::new(
                    PatternKind::FillInTemplate,
                    "PLA-{id}".into(),
                    true
                )]
            );
            assert!(!settings.launch_at_login());
        }
        assert!(runs.try_recv().is_ok());
        assert_eq!(doubles.browser.calls.get().len(), 1);
        assert_eq!(doubles.panel_shortcut.calls.get().len(), 2);
        assert_eq!(doubles.tray.calls.get().last().unwrap().1.tag(), "ja");
        for (cmd, body, kind) in [
            (
                "set_shortcut",
                json!({"keys":{"modifiers":[],"code":"KeyA"}}),
                "unsupported",
            ),
            (
                "set_collapsed",
                json!({"key":{"kind":"group","section":{"kind":"category","category":"review"},"group":""},"collapsed":true}),
                "invalidInput",
            ),
            (
                "set_language",
                json!({"preference":{"kind":"explicit","locale":"xx"}}),
                "invalidInput",
            ),
            (
                "open_target",
                json!({"url":"https://example.org/"}),
                "invalidInput",
            ),
        ] {
            assert_eq!(
                invoke(&webview, cmd, body).err(),
                Some(json!({"kind":kind}))
            );
        }
        invoke(&webview, "log_out", json!({})).unwrap();
        assert_eq!(
            invoke(&webview, "settings_state", json!({})).err(),
            Some(json!({"kind":"loggedOut"}))
        );
    }

    fn invoke(
        webview: &tauri::WebviewWindow<test::MockRuntime>,
        cmd: &str,
        body: serde_json::Value,
    ) -> Result<tauri::ipc::InvokeResponseBody, serde_json::Value> {
        test::get_ipc_response(
            webview,
            InvokeRequest {
                cmd: cmd.into(),
                callback: CallbackFn(0),
                error: CallbackFn(1),
                url: if cfg!(windows) {
                    "http://tauri.localhost"
                } else {
                    "tauri://localhost"
                }
                .parse()
                .unwrap(),
                body: tauri::ipc::InvokeBody::Json(body),
                headers: Default::default(),
                invoke_key: test::INVOKE_KEY.into(),
            },
        )
    }

    #[test]
    fn window_commands_resize_and_reuse_settings() {
        use crate::{panel_window::PanelOpen, settings_window::SettingsTitle};
        use tauri::Manager;
        let app = super::register(test::mock_builder())
            .plugin(tauri_plugin_positioner::init())
            .manage(PanelOpen::default())
            .manage(SettingsTitle::new(String::new()))
            .build(test::mock_context(test::noop_assets()))
            .unwrap();
        let webview =
            tauri::WebviewWindowBuilder::new(&app, panel_window::LABEL, Default::default())
                .build()
                .unwrap();
        for (cmd, body) in [
            ("resize_panel", json!({"height":377.5})),
            ("open_settings", json!({})),
        ] {
            invoke(&webview, cmd, body).unwrap();
        }
        assert!(app.get_webview_window(settings_window::LABEL).is_some());
        assert_eq!(app.webview_windows().len(), 2);
    }

    #[test]
    fn missing_panel_reports_failure() {
        let app = super::register(test::mock_builder())
            .build(test::mock_context(test::noop_assets()))
            .unwrap();
        let webview =
            tauri::WebviewWindowBuilder::new(&app, settings_window::LABEL, Default::default())
                .build()
                .unwrap();
        assert_eq!(
            invoke(&webview, "resize_panel", json!({"height":400})).err(),
            Some(json!({"kind":"windowFailed"}))
        );
    }
}
