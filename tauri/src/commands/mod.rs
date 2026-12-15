mod data;
mod flags;
mod launcher;
mod settings;
mod update;

use crate::events::{
    DataFailed, DataInstalled, DataProgress, MainReady, SettingsChanged, UpdateFailed,
    UpdateProgress, UpdateStaged,
};
use tauri_specta::{Builder, collect_commands, collect_events};

pub fn specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        .commands(collect_commands![
            data::get_data_info,
            data::check_data_update,
            data::install_data_update,
            flags::get_flags,
            launcher::prepare_main,
            launcher::main_ready,
            launcher::finish_launch,
            settings::get_settings,
            settings::update_settings,
            update::get_build_info,
            update::check_update,
            update::begin_update,
            update::apply_update,
            update::discard_update,
            update::get_pending_update,
        ])
        .events(collect_events![
            SettingsChanged,
            MainReady,
            UpdateProgress,
            UpdateStaged,
            UpdateFailed,
            DataProgress,
            DataInstalled,
            DataFailed
        ])
}
