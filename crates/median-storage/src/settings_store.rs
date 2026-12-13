use median_domain::settings::AppSettings;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

const SCHEMA_VERSION: u16 = 1;

type Migration = fn(&mut Value);

const MIGRATIONS: &[Migration] = &[];

#[derive(Debug, Error)]
pub enum SettingsStoreError {
    #[error("failed to read or write settings file: {0}")]
    Io(#[from] std::io::Error),
    #[error("failed to parse or serialize settings: {0}")]
    Json(#[from] serde_json::Error),
    #[error("settings file is not a valid settings document")]
    InvalidDocument,
    #[error("settings were written by a newer version of the app: schema {0}")]
    SchemaTooNew(u16),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SettingsDocument {
    schema_version: u16,
    settings: AppSettings,
}

pub struct SettingsStore {
    path: PathBuf,
}

impl SettingsStore {
    pub fn new(root_dir: &Path) -> Self {
        Self {
            path: root_dir.join("settings.json"),
        }
    }

    pub fn load(&self) -> Result<AppSettings, SettingsStoreError> {
        if !self.path.exists() {
            let defaults = AppSettings::default();
            tracing::info!(path = %self.path.display(), "settings file not found, creating defaults");
            self.save(&defaults)?;
            return Ok(defaults);
        }

        let raw = fs::read_to_string(&self.path)?;
        let mut document: Value = serde_json::from_str(&raw)?;
        migrate(&mut document)?;
        let document: SettingsDocument = serde_json::from_value(document)?;
        tracing::debug!(path = %self.path.display(), "settings loaded");
        Ok(document.settings)
    }

    pub fn save(&self, settings: &AppSettings) -> Result<(), SettingsStoreError> {
        let document = SettingsDocument {
            schema_version: SCHEMA_VERSION,
            settings: settings.clone(),
        };
        let raw = serde_json::to_string_pretty(&document)?;

        let tmp_path = self.path.with_extension("json.tmp");
        fs::write(&tmp_path, raw)?;
        fs::rename(&tmp_path, &self.path)?;
        tracing::debug!(path = %self.path.display(), "settings persisted");
        Ok(())
    }
}

fn migrate(document: &mut Value) -> Result<(), SettingsStoreError> {
    if !document.is_object() {
        return Err(SettingsStoreError::InvalidDocument);
    }

    let version = document
        .get("schemaVersion")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if version > u64::from(SCHEMA_VERSION) {
        return Err(SettingsStoreError::SchemaTooNew(version as u16));
    }

    for (index, step) in MIGRATIONS.iter().enumerate().skip(version as usize) {
        step(document);
        document["schemaVersion"] = Value::from(index as u16 + 1);
    }
    Ok(())
}
