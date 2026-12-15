use crate::state::AppState;
use median_app::flags;
use median_protocol::flags::FlagsSnapshot;
use tauri::State;

#[tauri::command]
#[specta::specta]
pub fn get_flags(state: State<'_, AppState>) -> FlagsSnapshot {
    flags::snapshot(&state.settings)
}
