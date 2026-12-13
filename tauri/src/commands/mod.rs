mod settings;
mod update;

use crate::events::{SettingsChanged, UpdateFailed, UpdateProgress, UpdateStaged};
use tauri_specta::{Builder, collect_commands, collect_events};

pub fn specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        .commands(collect_commands![
            settings::get_settings,
            settings::update_settings,
            update::get_build_info,
            update::check_update,
            update::begin_update,
            update::apply_update,
            update::discard_update,
            update::get_pending_update
        ])
        .events(collect_events![
            SettingsChanged,
            UpdateProgress,
            UpdateStaged,
            UpdateFailed
        ])
}
