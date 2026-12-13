use median_domain::settings::{AppSettings, ReleaseChannel};
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SettingsSnapshot {
    pub settings: AppSettings,
    pub effective_channel: ReleaseChannel,
    pub is_dev: bool,
}
