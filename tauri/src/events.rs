use median_protocol::settings::SettingsSnapshot;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri_specta::Event;

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
pub struct SettingsChanged {
    pub snapshot: SettingsSnapshot,
}
