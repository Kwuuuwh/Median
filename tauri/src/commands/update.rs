use crate::error::IpcError;
use crate::events::{UpdateArtifact, UpdateFailed, UpdateProgress, UpdateStaged};
use crate::state::AppState;
use median_app::build_info::build_info;
use median_app::update::StageArtifact;
use median_domain::settings::ReleaseChannel;
use median_domain::update::{ReleaseManifest, UpdateDecision};
use median_protocol::update::{BuildInfoSnapshot, UpdateCheck, UpdateCheckStatus};
use tauri::{AppHandle, State};
use tauri_specta::Event;

#[tauri::command]
#[specta::specta]
pub fn get_build_info() -> BuildInfoSnapshot {
    let info = build_info();
    BuildInfoSnapshot {
        r: info.r,
        commit: info.commit.clone(),
        built_at: info.built_at.clone(),
        display: info.display(),
    }
}

#[tauri::command]
#[specta::specta]
pub async fn check_update(
    state: State<'_, AppState>,
    channel: ReleaseChannel,
) -> Result<UpdateCheck, IpcError> {
    let (decision, manifest) = state.update.check(channel).await?;
    Ok(UpdateCheck {
        current_r: build_info().r,
        status: status_of(decision),
        manifest,
    })
}

fn status_of(decision: UpdateDecision) -> UpdateCheckStatus {
    match decision {
        UpdateDecision::UpToDate => UpdateCheckStatus::UpToDate,
        UpdateDecision::Available => UpdateCheckStatus::Available,
        UpdateDecision::Downgrade => UpdateCheckStatus::Downgrade,
    }
}

#[tauri::command]
#[specta::specta]
pub async fn begin_update(
    app: AppHandle,
    state: State<'_, AppState>,
    channel: ReleaseChannel,
    allow_downgrade: bool,
) -> Result<(), IpcError> {
    let service = state.update.clone();
    let progress_emitter = app.clone();
    let final_emitter = app.clone();

    tauri::async_runtime::spawn(async move {
        let result = service
            .stage(channel, allow_downgrade, |progress| {
                let artifact = match progress.artifact {
                    StageArtifact::App => UpdateArtifact::App,
                    StageArtifact::Collector => UpdateArtifact::Collector,
                };
                let event = UpdateProgress {
                    artifact,
                    received: progress.received,
                    total: progress.total,
                };
                if let Err(error) = event.emit(&progress_emitter) {
                    tracing::warn!(%error, "failed to emit UpdateProgress");
                }
            })
            .await;

        match result {
            Ok(manifest) => {
                if let Err(error) = (UpdateStaged { manifest }).emit(&final_emitter) {
                    tracing::warn!(%error, "failed to emit UpdateStaged");
                }
            }
            Err(error) => {
                tracing::warn!(%error, "update staging failed");
                if let Err(error) = (UpdateFailed {
                    message: error.to_string(),
                })
                .emit(&final_emitter)
                {
                    tracing::warn!(%error, "failed to emit UpdateFailed");
                }
            }
        }
    });

    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn apply_update(app: AppHandle, state: State<'_, AppState>) -> Result<(), IpcError> {
    let manifest = state.update.apply()?;
    tracing::info!(r = manifest.r, "update applied, restarting");
    app.exit(0);
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn discard_update(state: State<'_, AppState>) -> Result<(), IpcError> {
    state.update.discard_staging();
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn get_pending_update(state: State<'_, AppState>) -> Result<Option<ReleaseManifest>, IpcError> {
    Ok(state
        .update
        .pending()
        .filter(|manifest| manifest.r != build_info().r))
}
