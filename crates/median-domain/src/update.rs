use serde::{Deserialize, Serialize};
use specta::Type;
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseManifest {
    pub r: u32,
    pub commit: String,
    pub built_at: String,
    pub notes: Vec<String>,
    pub artifacts: ReleaseArtifacts,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseArtifacts {
    pub app: ReleaseArtifact,
    pub collector: ReleaseArtifact,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseArtifact {
    pub url: String,
    pub size: u64,
    pub blake3: String,
    // полное содержимое .sig-файла, как его пишет tauri signer
    pub signature: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateDecision {
    UpToDate,
    Available,
    Downgrade,
}

pub fn update_decision(current_r: u32, manifest_r: u32, allow_downgrade: bool) -> UpdateDecision {
    match manifest_r.cmp(&current_r) {
        Ordering::Greater => UpdateDecision::Available,
        Ordering::Less if allow_downgrade => UpdateDecision::Downgrade,
        _ => UpdateDecision::UpToDate,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_json() -> &'static str {
        r#"{
            "r": 34,
            "commit": "d1b6105bd",
            "builtAt": "27.11.2026, 20:55",
            "notes": ["feat(update): first signed release"],
            "artifacts": {
                "app": {
                    "url": "https://example.com/Median.exe",
                    "size": 1024,
                    "blake3": "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262",
                    "signature": "RUTL+BiQlwwNoZFpBT+XMS847SMJRTDUyPAVUlohsZHmu00gwKNWnAqvzqLLlTugdYk1C0bqrrRu6X5wOTVNlsSqfj4L9pH1rwg="
                },
                "collector": {
                    "url": "https://example.com/collector.zip",
                    "size": 2048,
                    "blake3": "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262",
                    "signature": "RUTL+BiQlwwNoZFpBT+XMS847SMJRTDUyPAVUlohsZHmu00gwKNWnAqvzqLLlTugdYk1C0bqrrRu6X5wOTVNlsSqfj4L9pH1rwg="
                }
            }
        }"#
    }

    #[test]
    fn manifest_parses_camel_case() {
        let manifest: ReleaseManifest = serde_json::from_str(sample_json()).unwrap();
        assert_eq!(manifest.r, 34);
        assert_eq!(manifest.artifacts.app.size, 1024);
        assert_eq!(manifest.notes.len(), 1);
    }

    #[test]
    fn decision_compares_r_versions() {
        assert_eq!(update_decision(31, 34, false), UpdateDecision::Available);
        assert_eq!(update_decision(31, 31, false), UpdateDecision::UpToDate);
        // откат без подтверждения выглядит как «актуально»
        assert_eq!(update_decision(34, 31, false), UpdateDecision::UpToDate);
        assert_eq!(update_decision(34, 31, true), UpdateDecision::Downgrade);
    }
}
