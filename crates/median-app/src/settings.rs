use median_domain::settings::{AppSettings, ReleaseChannel, SettingsError, SettingsPatch};
use median_protocol::settings::SettingsSnapshot;
use median_storage::settings_store::{SettingsStore, SettingsStoreError};
use std::path::Path;
use std::sync::RwLock;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SettingsServiceError {
    #[error(transparent)]
    Io(#[from] SettingsStoreError),
    #[error(transparent)]
    Invalid(#[from] SettingsError),
}

pub struct SettingsService {
    store: SettingsStore,
    dev_channel: bool,
    cache: RwLock<AppSettings>,
}

impl SettingsService {
    pub fn new(storage_dir: &Path, dev_channel: bool) -> Self {
        Self {
            store: SettingsStore::new(storage_dir),
            dev_channel,
            cache: RwLock::new(AppSettings::default()),
        }
    }

    pub fn load(&self) -> Result<(), SettingsServiceError> {
        *self.cache.write().expect("settings cache poisoned") = self.store.load()?;
        Ok(())
    }

    pub fn snapshot(&self) -> SettingsSnapshot {
        let settings = self.cache.read().expect("settings cache poisoned").clone();
        self.build_snapshot(&settings)
    }

    pub fn update(&self, patch: &SettingsPatch) -> Result<SettingsSnapshot, SettingsServiceError> {
        let mut settings = self.cache.read().expect("settings cache poisoned").clone();
        settings.apply(patch)?;
        self.store.save(&settings)?;
        *self.cache.write().expect("settings cache poisoned") = settings;
        Ok(self.snapshot())
    }

    fn build_snapshot(&self, settings: &AppSettings) -> SettingsSnapshot {
        SettingsSnapshot {
            settings: settings.clone(),
            effective_channel: if self.dev_channel {
                ReleaseChannel::Dev
            } else {
                settings.channel
            },
            is_dev: self.dev_channel,
        }
    }
}
