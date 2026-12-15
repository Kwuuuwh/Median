use crate::autostart;
use crate::{error::IpcError, events::SettingsChanged, state::AppState};
use median_domain::settings::SettingsPatch;
use median_protocol::settings::SettingsSnapshot;
use tauri::{AppHandle, State};
use tauri_specta::Event;

#[tauri::command]
#[specta::specta]
pub fn get_settings(state: State<'_, AppState>) -> SettingsSnapshot {
    state.settings.snapshot()
}

#[tauri::command]
#[specta::specta]
pub fn update_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    patch: SettingsPatch,
) -> Result<SettingsSnapshot, IpcError> {
    let snapshot = state.settings.update(&patch)?;
    autostart::sync(&app, snapshot.settings.launch_on_startup);
    if let Err(error) = (SettingsChanged {
        snapshot: snapshot.clone(),
    })
    .emit(&app)
    {
        tracing::warn!(%error, "failed to emit SettingsChanged");
    }
    Ok(snapshot)
}
