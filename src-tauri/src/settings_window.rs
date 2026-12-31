use tauri::{AppHandle, Manager, Runtime, WebviewWindowBuilder};

pub(crate) const LABEL: &str = "settings";
pub(crate) const TITLE_KEY: &str = "settings.title";

// Serialize creation and locale changes, including simultaneous menu and IPC requests.
pub(crate) struct SettingsTitle(tauri::async_runtime::Mutex<String>);

impl SettingsTitle {
    pub(crate) fn new(title: String) -> Self {
        Self(title.into())
    }
}

pub(crate) async fn set_title<R: Runtime>(app: &AppHandle<R>, title: String) -> tauri::Result<()> {
    let state = app.state::<SettingsTitle>();
    let mut current = state.0.lock().await;
    *current = title;
    if let Some(window) = app.get_webview_window(LABEL) {
        window.set_title(&current)?;
    }
    Ok(())
}

pub(crate) async fn open_settings<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let state = app.state::<SettingsTitle>();
    let title = state.0.lock().await;
    if let Some(window) = app.get_webview_window(LABEL) {
        window.unminimize()?;
        window.show()?;
        return window.set_focus();
    }
    WebviewWindowBuilder::new(
        app,
        LABEL,
        tauri::WebviewUrl::App("index.html?window=settings".into()),
    )
    .title(title.as_str())
    .inner_size(754., 466.)
    .decorations(true)
    .skip_taskbar(true)
    .build()?
    .set_focus()
}
