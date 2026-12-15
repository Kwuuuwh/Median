use crate::error::IpcError;
use crate::events::MainReady;
use crate::state::AppState;
use crate::windows;
use tauri::{AppHandle, Manager, State};
use tauri_specta::Event;

#[tauri::command]
#[specta::specta]
pub fn prepare_main(app: AppHandle, state: State<'_, AppState>) -> Result<(), IpcError> {
    if app.get_webview_window("main").is_some() {
        return Ok(());
    }
    windows::main::create(&app, &state.paths.webview)
        .map(|_| ())
        .map_err(IpcError::from)
}

#[tauri::command]
#[specta::specta]
pub fn main_ready(app: AppHandle) {
    if app.get_webview_window("launcher").is_some() {
        if let Err(error) = (MainReady {}).emit(&app) {
            tracing::warn!(%error, "failed to emit MainReady");
        }
        return;
    }
    windows::main::show(&app);
}

#[tauri::command]
#[specta::specta]
pub fn finish_launch(app: AppHandle) {
    windows::main::show(&app);
    if let Some(window) = app.get_webview_window("launcher") {
        let _ = window.close();
    }
}
