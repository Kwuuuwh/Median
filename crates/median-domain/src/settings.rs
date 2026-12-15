use serde::{Deserialize, Serialize};
use specta::Type;
use thiserror::Error;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Language {
    #[default]
    Ru,
    En,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ReleaseChannel {
    #[default]
    Stable,
    Preview,
    Dev,
}

impl ReleaseChannel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Preview => "preview",
            Self::Dev => "dev",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum AccentColor {
    #[default]
    Amber,
    Gold,
    Cyan,
    Emerald,
    Violet,
    Rose,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum SurfaceTheme {
    #[default]
    Zinc,
    Slate,
    Void,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(default, rename_all = "camelCase")]
pub struct AppSettings {
    pub language: Language,
    pub accent: AccentColor,
    pub surface: SurfaceTheme,
    pub channel: ReleaseChannel,
    pub whisper_sound: bool,
    pub whisper_volume: u8,
    pub launch_on_startup: bool,
    pub close_to_tray: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: Language::Ru,
            accent: AccentColor::Amber,
            surface: SurfaceTheme::Zinc,
            whisper_sound: true,
            whisper_volume: 80,
            channel: ReleaseChannel::Stable,
            launch_on_startup: false,
            close_to_tray: true,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(default, rename_all = "camelCase")]
pub struct SettingsPatch {
    #[specta(optional)]
    pub language: Option<Language>,
    #[specta(optional)]
    pub accent: Option<AccentColor>,
    #[specta(optional)]
    pub surface: Option<SurfaceTheme>,
    #[specta(optional)]
    pub channel: Option<ReleaseChannel>,
    #[specta(optional)]
    pub whisper_sound: Option<bool>,
    #[specta(optional)]
    pub whisper_volume: Option<u8>,
    #[specta(optional)]
    pub launch_on_startup: Option<bool>,
    #[specta(optional)]
    pub close_to_tray: Option<bool>,
}

#[derive(Debug, Error)]
pub enum SettingsError {
    #[error("the dev channel cannot be selected in settings")]
    DevChannelForbidden,
    #[error("whisper volume must be between 0 and 100")]
    VolumeOutOfRange,
}

impl AppSettings {
    pub fn apply(&mut self, patch: &SettingsPatch) -> Result<(), SettingsError> {
        if patch
            .channel
            .is_some_and(|channel| channel == ReleaseChannel::Dev)
        {
            return Err(SettingsError::DevChannelForbidden);
        }
        if patch.whisper_volume.is_some_and(|volume| volume > 100) {
            return Err(SettingsError::VolumeOutOfRange);
        }

        if let Some(language) = patch.language {
            self.language = language;
        }
        if let Some(accent) = patch.accent {
            self.accent = accent;
        }
        if let Some(surface) = patch.surface {
            self.surface = surface;
        }
        if let Some(channel) = patch.channel {
            self.channel = channel;
        }
        if let Some(whisper_sound) = patch.whisper_sound {
            self.whisper_sound = whisper_sound;
        }
        if let Some(whisper_volume) = patch.whisper_volume {
            self.whisper_volume = whisper_volume;
        }
        if let Some(launch_on_startup) = patch.launch_on_startup {
            self.launch_on_startup = launch_on_startup;
        }
        if let Some(close_to_tray) = patch.close_to_tray {
            self.close_to_tray = close_to_tray;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patch_merges_only_present_fields() {
        let mut settings = AppSettings::default();
        settings
            .apply(&SettingsPatch {
                accent: Some(AccentColor::Cyan),
                ..Default::default()
            })
            .unwrap();

        assert_eq!(settings.accent, AccentColor::Cyan);
        assert_eq!(settings.language, Language::Ru);
    }

    #[test]
    fn dev_channel_is_rejected() {
        let mut settings = AppSettings::default();
        let result = settings.apply(&SettingsPatch {
            channel: Some(ReleaseChannel::Dev),
            ..Default::default()
        });

        assert!(matches!(result, Err(SettingsError::DevChannelForbidden)));
    }

    #[test]
    fn volume_is_bounded() {
        let mut settings = AppSettings::default();
        let result = settings.apply(&SettingsPatch {
            whisper_volume: Some(101),
            ..Default::default()
        });

        assert!(matches!(result, Err(SettingsError::VolumeOutOfRange)));
        assert_eq!(settings.whisper_volume, 80);
    }
}
