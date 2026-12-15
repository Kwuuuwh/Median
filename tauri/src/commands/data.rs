use crate::error::IpcError;
use crate::events::{DataFailed, DataInstalled, DataProgress};
use crate::state::AppState;
use median_protocol::data::{DataInfoSnapshot, DataUpdateCheck};
use tauri::{AppHandle, State};
use tauri_specta::Event;

#[tauri::command]
#[specta::specta]
pub fn get_data_info(state: State<'_, AppState>) -> DataInfoSnapshot {
    state.data.snapshot()
}

#[tauri::command]
#[specta::specta]
pub async fn check_data_update(state: State<'_, AppState>) -> Result<DataUpdateCheck, IpcError> {
    Ok(state.data.check().await?)
}

#[tauri::command]
#[specta::specta]
pub async fn install_data_update(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), IpcError> {
    let service = state.data.clone();
    let progress_emitter = app.clone();
    let final_emitter = app.clone();

    tauri::async_runtime::spawn(async move {
        let result = service
            .install(|progress| {
                let event = DataProgress {
                    received: progress.received,
                    total: progress.total,
                };
                if let Err(error) = event.emit(&progress_emitter) {
                    tracing::warn!(%error, "failed to emit DataProgress");
                }
            })
            .await;

        match result {
            Ok(manifest) => {
                if let Err(error) = (DataInstalled {
                    version: manifest.version,
                })
                .emit(&final_emitter)
                {
                    tracing::warn!(%error, "failed to emit DataInstalled");
                }
            }
            Err(error) => {
                tracing::warn!(%error, "data install failed");
                if let Err(error) = (DataFailed {
                    message: error.to_string(),
                })
                .emit(&final_emitter)
                {
                    tracing::warn!(%error, "failed to emit DataFailed");
                }
            }
        }
    });

    Ok(())
}
