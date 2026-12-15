use crate::build_info::{build_info, update_pubkey};
use crate::paths::AppPaths;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use median_domain::settings::ReleaseChannel;
use median_domain::update::{ReleaseManifest, UpdateDecision, update_decision};
use median_game::download::{
    DownloadError, DownloadExpectation, DownloadProgress, blake3_hex, download, fetch,
};
use minisign_verify::{PublicKey, Signature};
use std::fs;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use thiserror::Error;
use zip::ZipArchive;

const RELEASES_BASE_URL: &str = "https://github.com/Kwuuuwh/Median/releases/download";

#[derive(Debug, Error)]
pub enum UpdateError {
    #[error("update check is disabled on the dev channel")]
    DevChannel,
    #[error("another update task is already running")]
    AlreadyRunning,
    #[error("release r{0} is older than the current build; rollback must be confirmed")]
    DowngradeNotConfirmed(u32),
    #[error("release r{0} is already installed")]
    AlreadyCurrent(u32),
    #[error("update signature is invalid")]
    BadSignature,
    #[error("installed update failed the checksum check")]
    Integrity,
    #[error("release build has no signing key configured")]
    UnsignedBuild,
    #[error("collector archive contains an unsafe path: {0}")]
    UnsafePath(String),
    #[error("download failed: {0}")]
    Download(#[from] DownloadError),
    #[error("failed to read manifest: {0}")]
    Manifest(#[from] serde_json::Error),
    #[error("archive operation failed: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("io failed: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageArtifact {
    App,
    Collector,
}

#[derive(Debug, Clone, Copy)]
pub struct StageProgress {
    pub artifact: StageArtifact,
    pub received: u64,
    pub total: u64,
}

pub struct UpdateService {
    paths: AppPaths,
    staging_in_progress: AtomicBool,
}

impl UpdateService {
    pub fn new(paths: AppPaths) -> Self {
        Self {
            paths,
            staging_in_progress: AtomicBool::new(false),
        }
    }

    fn staging_dir(&self) -> PathBuf {
        self.paths.update.join("staging")
    }

    pub async fn check(
        &self,
        channel: ReleaseChannel,
    ) -> Result<(UpdateDecision, Option<ReleaseManifest>), UpdateError> {
        if channel == ReleaseChannel::Dev {
            return Ok((UpdateDecision::UpToDate, None));
        }
        let manifest = self.fetch_manifest(channel).await?;
        let decision = update_decision(build_info().r, manifest.r, true);
        let manifest = (decision != UpdateDecision::UpToDate).then_some(manifest);
        Ok((decision, manifest))
    }

    async fn fetch_manifest(
        &self,
        channel: ReleaseChannel,
    ) -> Result<ReleaseManifest, UpdateError> {
        let raw = fetch(&fetch_manifest_url(channel)).await?;
        Ok(serde_json::from_slice(&raw)?)
    }

    pub async fn stage(
        &self,
        channel: ReleaseChannel,
        allow_downgrade: bool,
        mut on_progress: impl FnMut(StageProgress) + Send,
    ) -> Result<ReleaseManifest, UpdateError> {
        if channel == ReleaseChannel::Dev {
            return Err(UpdateError::DevChannel);
        }
        if self.staging_in_progress.swap(true, Ordering::SeqCst) {
            return Err(UpdateError::AlreadyRunning);
        }
        let result = self
            .stage_inner(channel, allow_downgrade, &mut on_progress)
            .await;
        self.staging_in_progress.store(false, Ordering::SeqCst);
        result
    }

    async fn stage_inner(
        &self,
        channel: ReleaseChannel,
        allow_downgrade: bool,
        on_progress: &mut (impl FnMut(StageProgress) + Send),
    ) -> Result<ReleaseManifest, UpdateError> {
        let manifest = self.fetch_manifest(channel).await?;
        let current_r = build_info().r;
        if manifest.r < current_r && !allow_downgrade {
            return Err(UpdateError::DowngradeNotConfirmed(manifest.r));
        }
        if manifest.r == current_r {
            return Err(UpdateError::AlreadyCurrent(manifest.r));
        }

        let staging = self.staging_dir();
        fs::create_dir_all(&staging)?;

        let app_bytes = self
            .fetch_artifact(&manifest.artifacts.app, StageArtifact::App, on_progress)
            .await?;
        fs::write(staging.join("median.exe"), &app_bytes)?;

        let collector_bytes = self
            .fetch_artifact(
                &manifest.artifacts.collector,
                StageArtifact::Collector,
                on_progress,
            )
            .await?;
        fs::write(staging.join("collector.zip"), &collector_bytes)?;

        fs::write(
            staging.join("manifest.json"),
            serde_json::to_vec_pretty(&manifest)?,
        )?;

        Ok(manifest)
    }

    async fn fetch_artifact(
        &self,
        artifact: &median_domain::update::ReleaseArtifact,
        kind: StageArtifact,
        on_progress: &mut (impl FnMut(StageProgress) + Send),
    ) -> Result<Vec<u8>, UpdateError> {
        let expectation = DownloadExpectation {
            size: artifact.size,
            blake3: artifact.blake3.clone(),
        };
        let mut artifact_progress = |progress: DownloadProgress| {
            on_progress(StageProgress {
                artifact: kind,
                received: progress.received,
                total: progress.total,
            });
        };
        let bytes = download(&artifact.url, &expectation, &mut artifact_progress).await?;
        verify_signature(&bytes, &artifact.signature)?;
        Ok(bytes)
    }

    pub fn apply(&self) -> Result<ReleaseManifest, UpdateError> {
        let staging = self.staging_dir();
        let manifest: ReleaseManifest =
            serde_json::from_slice(&fs::read(staging.join("manifest.json"))?)?;

        self.replace_collector(&staging.join("collector.zip"))?;

        let exe = std::env::current_exe()?;
        let backup = exe.with_extension("exe.old");

        fs::rename(&exe, &backup)?;
        if let Err(error) = fs::copy(staging.join("median.exe"), &exe) {
            fs::rename(&backup, &exe)?;
            return Err(error.into());
        }

        let installed = fs::read(&exe)?;
        if blake3_hex(&installed) != manifest.artifacts.app.blake3.to_lowercase() {
            fs::rename(&backup, &exe)?;
            return Err(UpdateError::Integrity);
        }

        Command::new(&exe).spawn()?;
        fs::remove_dir_all(&staging).ok();
        Ok(manifest)
    }

    fn replace_collector(&self, archive_path: &Path) -> Result<(), UpdateError> {
        let file = fs::File::open(archive_path)?;
        let mut archive = ZipArchive::new(BufReader::new(file))?;

        let extracted = self.paths.update.join("collector.new");
        fs::remove_dir_all(&extracted).ok();
        fs::create_dir_all(&extracted)?;

        for index in 0..archive.len() {
            let mut entry = archive.by_index(index)?;

            let relative = entry.enclosed_name().ok_or_else(|| {
                let name = entry
                    .name()
                    .map(|c| c.into_owned())
                    .unwrap_or_else(|_| "unknown".to_string());
                UpdateError::UnsafePath(name)
            })?;

            let destination = extracted.join(relative);
            if entry.is_dir() {
                fs::create_dir_all(&destination)?;
            } else {
                if let Some(parent) = destination.parent() {
                    fs::create_dir_all(parent)?;
                }
                let mut output = fs::File::create(&destination)?;
                std::io::copy(&mut entry, &mut output)?;
            }
        }

        fs::remove_dir_all(&self.paths.collector).ok();
        fs::rename(&extracted, &self.paths.collector)?;
        Ok(())
    }

    pub fn pending(&self) -> Option<ReleaseManifest> {
        let raw = fs::read(self.staging_dir().join("manifest.json")).ok()?;
        serde_json::from_slice(&raw).ok()
    }

    pub fn recover(&self) -> Option<ReleaseManifest> {
        self.remove_backup();
        let current_r = build_info().r;
        match self.pending() {
            Some(manifest) if manifest.r != current_r => Some(manifest),
            _ => {
                self.discard_staging();
                None
            }
        }
    }

    pub fn discard_staging(&self) {
        fs::remove_dir_all(self.staging_dir()).ok();
        fs::remove_dir_all(self.paths.update.join("collector.new")).ok();
    }

    fn remove_backup(&self) {
        let Ok(exe) = std::env::current_exe() else {
            return;
        };
        let backup = exe.with_extension("exe.old");
        if backup.exists() && fs::remove_file(&backup).is_ok() {
            tracing::info!(backup = %backup.display(), "removed previous executable backup");
        }
    }
}

fn fetch_manifest_url(channel: ReleaseChannel) -> String {
    match std::env::var("MEDIAN_UPDATE_BASE") {
        Ok(base) if !base.is_empty() => format!("{base}/{}/latest.json", channel.as_str()),
        _ => format!("{RELEASES_BASE_URL}/{}/latest.json", channel.as_str()),
    }
}

// minisign-verify needs the whole .sig text, comments included
fn signature_text(raw: &str) -> Result<String, UpdateError> {
    let trimmed = raw.trim();
    // tauri signer writes the .sig base64-encoded around the standard minisign text
    if trimmed.starts_with("untrusted comment:") {
        return Ok(trimmed.to_string());
    }
    let decoded = BASE64
        .decode(trimmed)
        .map_err(|_| UpdateError::BadSignature)?;
    String::from_utf8(decoded).map_err(|_| UpdateError::BadSignature)
}

fn verify_signature(data: &[u8], signature_raw: &str) -> Result<(), UpdateError> {
    let pubkey_b64 = update_pubkey();
    if pubkey_b64.is_empty() {
        if cfg!(debug_assertions) {
            tracing::warn!(
                "update signature check skipped: debug build without MEDIAN_UPDATE_PUBKEY"
            );
            return Ok(());
        }
        return Err(UpdateError::UnsignedBuild);
    }
    let key = PublicKey::from_base64(pubkey_b64).map_err(|_| UpdateError::UnsignedBuild)?;
    let signature = Signature::decode(&signature_text(signature_raw)?)
        .map_err(|_| UpdateError::BadSignature)?;
    // true: accepts both tauri (ED, prehash) and classic minisign (Ed) signatures
    key.verify(data, &signature, true)
        .map_err(|_| UpdateError::BadSignature)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_PUBKEY: &str = "RWTL+BiQlwwNobr5NXcGDdhuTjCdTxSsLY+1Ml0c/0+N8b9GjqxJz6Wp";
    // full .sig as written by `tauri signer sign` (base64 over minisign text)
    const TEST_SIG_FILE: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVUTCtCaVFsd3dOb1pGcEJUK1hNUzg0N1NNSlJURFV5UEFWVWxvaHNaSG11MDBnd0tOV25BcXZ6cUxMbFR1Z2RZazFDMGJxcnJSdTZYNXdPVFZObHNTcWZqNEw5cEgxcndnPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk3MTMwMDQ5CWZpbGU6ZGF0YS5iaW4KeExoV1dveUU5L25wVGFUcXBYb0hoaG41S0lod0JYc3QzVGdWcHgwRVBxWlBEV3VJSjZRbHNtRHVtaDBqNlAxM3VzRUQ3NzVYc2NNVXpwZUNKaTg5Q1E9PQo=";

    fn test_paths(root: &Path) -> AppPaths {
        AppPaths {
            root: root.to_path_buf(),
            logs: root.join("logs"),
            webview: root.join("webview"),
            storage: root.join("storage"),
            update: root.join("update"),
            collector: root.join("collector"),
            data: root.join("data"),
        }
    }

    fn temp_root(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "median-update-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn signature_accepts_signed_data() {
        let key = PublicKey::from_base64(TEST_PUBKEY).unwrap();
        let signature = Signature::decode(&signature_text(TEST_SIG_FILE).unwrap()).unwrap();

        key.verify(b"test data", &signature, true)
            .expect("must verify");
        key.verify(b"tampered data", &signature, true)
            .expect_err("must fail");
    }

    #[test]
    fn pending_reads_staged_manifest() {
        let root = temp_root("pending");
        let service = UpdateService::new(test_paths(&root));
        assert!(service.pending().is_none());

        let staging = root.join("update").join("staging");
        fs::create_dir_all(&staging).unwrap();
        let manifest: ReleaseManifest = serde_json::from_str(
            r#"{
                "r": 2, "commit": "abc", "builtAt": "01.01.2027, 00:00", "notes": [],
                "artifacts": {
                    "app": { "url": "u", "size": 1, "blake3": "h", "signature": "s" },
                    "collector": { "url": "u", "size": 1, "blake3": "h", "signature": "s" }
                }
            }"#,
        )
        .unwrap();
        fs::write(
            staging.join("manifest.json"),
            serde_json::to_vec_pretty(&manifest).unwrap(),
        )
        .unwrap();

        let pending = service.pending().expect("staged manifest must be found");
        assert_eq!(pending.r, 2);
        fs::remove_dir_all(&root).ok();
    }
}
