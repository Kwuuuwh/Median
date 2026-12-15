use std::{fs, path::PathBuf};

use crate::paths::AppPaths;
use median_domain::data::{DataManifest, version_gt};
use median_game::{
    catalog::{self, DEFAULT_DATA_BASE, DataError},
    download::DownloadProgress,
};
use median_protocol::data::{DataInfoSnapshot, DataUpdateCheck, DataUpdateStatus};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DataServiceError {
    #[error(transparent)]
    Data(#[from] DataError),
}

pub struct DataService {
    base: String,
    root: PathBuf,
}

impl DataService {
    pub fn new(paths: &AppPaths) -> Self {
        Self {
            base: std::env::var("MEDIAN_DATA_BASE")
                .ok()
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| DEFAULT_DATA_BASE.to_owned()),
            root: paths.data.clone(),
        }
    }

    pub fn installed(&self) -> Option<DataManifest> {
        let raw = fs::read(self.root.join("manifest.json")).ok()?;
        serde_json::from_slice(&raw).ok()
    }

    pub fn snapshot(&self) -> DataInfoSnapshot {
        DataInfoSnapshot {
            version: self.installed().map(|manifest| manifest.version),
        }
    }

    pub async fn check(&self) -> Result<DataUpdateCheck, DataServiceError> {
        let latest = catalog::fetch_manifest(&self.base).await?;
        let update_available = self
            .installed()
            .is_none_or(|current| version_gt(&latest.version, &current.version));
        Ok(DataUpdateCheck {
            current_version: self.installed().map(|manifest| manifest.version),
            latest_version: Some(latest.version),
            status: if update_available {
                DataUpdateStatus::Available
            } else {
                DataUpdateStatus::UpToDate
            },
        })
    }

    pub async fn install(
        &self,
        on_progress: impl FnMut(DownloadProgress) + Send,
    ) -> Result<DataManifest, DataServiceError> {
        Ok(catalog::install(&self.base, &self.root, on_progress).await?)
    }
}
