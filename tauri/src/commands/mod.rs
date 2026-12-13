mod settings;

use crate::events::SettingsChanged;
use tauri_specta::{Builder, collect_commands, collect_events};

pub fn specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        .commands(collect_commands![
            settings::get_settings,
            settings::update_settings
        ])
        .events(collect_events![SettingsChanged])
}
