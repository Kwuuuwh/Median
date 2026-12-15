use median_domain::update::ReleaseManifest;
use median_protocol::settings::SettingsSnapshot;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri_specta::Event;

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
pub struct SettingsChanged {
    pub snapshot: SettingsSnapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProgress {
    pub artifact: UpdateArtifact,
    pub received: u64,
    pub total: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum UpdateArtifact {
    App,
    Collector,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct UpdateStaged {
    pub manifest: ReleaseManifest,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct UpdateFailed {
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
pub struct MainReady;

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct DataProgress {
    pub received: u64,
    pub total: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
pub struct DataInstalled {
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
pub struct DataFailed {
    pub message: String,
}
