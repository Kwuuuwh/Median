use crate::error::IpcError;
use crate::events::MainReady;
use crate::windows::manager;
use tauri::{AppHandle, Manager};
use tauri_specta::Event;

#[tauri::command]
#[specta::specta]
pub fn prepare_main(app: AppHandle) -> Result<(), IpcError> {
    manager::create_main(&app)
        .map(|_| ())
        .map_err(IpcError::from)
}

#[tauri::command]
#[specta::specta]
pub fn main_ready(app: AppHandle) {
    if app.get_webview_window(manager::LAUNCHER_LABEL).is_some() {
        if let Err(error) = (MainReady {}).emit(&app) {
            tracing::warn!(%error, "failed to emit MainReady");
        }
        return;
    }
    manager::show_main(&app);
}

#[tauri::command]
#[specta::specta]
pub fn finish_launch(app: AppHandle) {
    manager::show_main(&app);
    manager::close_launcher(&app);
}
