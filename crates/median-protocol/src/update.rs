use median_domain::update::ReleaseManifest;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BuildInfoSnapshot {
    pub r: u32,
    pub commit: String,
    pub built_at: String,
    pub display: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum UpdateCheckStatus {
    UpToDate,
    Available,
    Downgrade,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheck {
    pub current_r: u32,
    pub status: UpdateCheckStatus,
    pub manifest: Option<ReleaseManifest>,
}
