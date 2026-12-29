use super::dto::*;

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
fn panel_state() -> Result<PanelStateDto, CommandErrorDto> {
    Err(CommandErrorDto::NotWired)
}

#[tauri::command]
fn set_view(view: ViewDto) -> Result<(), CommandErrorDto> {
    let _ = view;
    Err(CommandErrorDto::NotWired)
}

#[tauri::command]
fn set_search_query(query: String) -> Result<(), CommandErrorDto> {
    let _ = query;
    Err(CommandErrorDto::NotWired)
}

#[tauri::command]
fn set_collapsed(key: CollapseKeyDto, collapsed: bool) -> Result<(), CommandErrorDto> {
    let _ = (key, collapsed);
    Err(CommandErrorDto::NotWired)
}

#[tauri::command]
fn refresh() -> Result<(), CommandErrorDto> {
    Err(CommandErrorDto::NotWired)
}

#[tauri::command]
fn open_target(url: String) -> Result<(), CommandErrorDto> {
    let _ = url;
    Err(CommandErrorDto::NotWired)
}

#[tauri::command]
fn panel_closed() -> Result<(), CommandErrorDto> {
    Err(CommandErrorDto::NotWired)
}

#[tauri::command]
fn resize_panel(height: f64) -> Result<(), CommandErrorDto> {
    let _ = height;
    Err(CommandErrorDto::NotWired)
}

#[tauri::command]
fn open_settings(page: Option<SettingsPageDto>) -> Result<(), CommandErrorDto> {
    let _ = page;
    Err(CommandErrorDto::NotWired)
}

#[tauri::command]
fn start_login(scope: AccessScopeDto) -> Result<(), CommandErrorDto> {
    let _ = scope;
    Err(CommandErrorDto::NotWired)
}

#[tauri::command]
fn cancel_login() -> Result<(), CommandErrorDto> {
    Err(CommandErrorDto::NotWired)
}

#[tauri::command]
fn login_with_token(token: String) -> Result<(), LoginErrorDto> {
    let _ = token;
    Err(LoginErrorDto::NotWired)
}

#[tauri::command]
fn log_out() -> Result<(), CommandErrorDto> {
    Err(CommandErrorDto::NotWired)
}

#[tauri::command]
fn settings_state() -> Result<SettingsStateDto, CommandErrorDto> {
    Err(CommandErrorDto::NotWired)
}

#[tauri::command]
fn repositories(query: String) -> Result<RepositoryListDto, CommandErrorDto> {
    let _ = query;
    Err(CommandErrorDto::NotWired)
}

#[tauri::command]
fn set_repository_muted(repository: RepositoryNameDto, muted: bool) -> Result<(), CommandErrorDto> {
    let _ = (repository, muted);
    Err(CommandErrorDto::NotWired)
}

#[tauri::command]
fn set_bot_trusted(login: String, trusted: bool) -> Result<(), CommandErrorDto> {
    let _ = (login, trusted);
    Err(CommandErrorDto::NotWired)
}

#[tauri::command]
fn set_language(preference: LanguagePreferenceDto) -> Result<(), CommandErrorDto> {
    let _ = preference;
    Err(CommandErrorDto::NotWired)
}

#[tauri::command]
fn set_launch_at_login(enabled: bool) -> Result<(), CommandErrorDto> {
    let _ = enabled;
    Err(CommandErrorDto::NotWired)
}

#[tauri::command]
fn set_shortcut(keys: Option<ShortcutDto>) -> Result<(), ShortcutErrorDto> {
    let _ = keys;
    Err(ShortcutErrorDto::NotWired)
}

#[tauri::command]
fn save_patterns(patterns: Vec<PatternRuleDto>) -> Result<(), PatternErrorDto> {
    let _ = patterns;
    Err(PatternErrorDto::NotWired)
}

#[tauri::command]
fn preview_pattern(source: String) -> Result<PatternPreviewDto, CommandErrorDto> {
    let _ = source;
    Err(CommandErrorDto::NotWired)
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use tauri::{ipc::CallbackFn, test, webview::InvokeRequest};

    #[test]
    fn accepts_client_calls() {
        let app = super::register(test::mock_builder())
            .build(test::mock_context(test::noop_assets()))
            .unwrap();
        let webview = tauri::WebviewWindowBuilder::new(&app, "panel", Default::default())
            .build()
            .unwrap();
        for (cmd, body) in [
            ("panel_state", json!({})),
            ("set_view", json!({"view":"byRepository"})),
            ("set_search_query", json!({"query":"retry"})),
            (
                "set_collapsed",
                json!({"key":{"kind":"group","section":{"kind":"category","category":"review"},"group":"PLA-482"},"collapsed":true}),
            ),
            ("refresh", json!({})),
            ("open_target", json!({"url":"https://github.com/"})),
            ("panel_closed", json!({})),
            ("resize_panel", json!({"height":377.5})),
            ("open_settings", json!({"page":"grouping"})),
            ("start_login", json!({"scope":"publicOnly"})),
            ("cancel_login", json!({})),
            ("login_with_token", json!({"token":"test"})),
            ("log_out", json!({})),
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
                json!({"keys":{"modifiers":["control"],"key":"K"}}),
            ),
            (
                "save_patterns",
                json!({"patterns":[{"kind":"fillInTemplate","source":"PLA-{id}","enabled":true}]}),
            ),
            ("preview_pattern", json!({"source":"PLA-{id}"})),
            ("open_settings", json!({})),
            ("set_shortcut", json!({})),
        ] {
            let response = test::get_ipc_response(
                &webview,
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
            );
            assert_eq!(response.err(), Some(json!({"kind":"notWired"})), "{cmd}");
        }
    }
}
