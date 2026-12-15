use median_app::data::DataServiceError;
use median_app::settings::SettingsServiceError;
use serde::Serialize;
use specta::Type;

#[derive(Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct IpcError {
    pub code: IpcErrorCode,
    pub message: String,
    pub detail: Option<String>,
    pub retryable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum IpcErrorCode {
    Internal,
    SettingsInvalid,
    Update,
    Data,
}

impl IpcError {
    pub fn internal(detail: impl Into<String>) -> Self {
        Self {
            code: IpcErrorCode::Internal,
            message: "internal error".into(),
            detail: Some(detail.into()),
            retryable: true,
        }
    }

    pub fn settings_invalid(message: impl Into<String>) -> Self {
        Self {
            code: IpcErrorCode::SettingsInvalid,
            message: message.into(),
            detail: None,
            retryable: false,
        }
    }
}

impl std::fmt::Display for IpcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for IpcError {}

impl From<anyhow::Error> for IpcError {
    fn from(error: anyhow::Error) -> Self {
        Self::internal(error.to_string())
    }
}

impl From<SettingsServiceError> for IpcError {
    fn from(error: SettingsServiceError) -> Self {
        match error {
            SettingsServiceError::Io(error) => Self::internal(error.to_string()),
            SettingsServiceError::Invalid(error) => Self::settings_invalid(error.to_string()),
        }
    }
}

impl From<median_app::update::UpdateError> for IpcError {
    fn from(error: median_app::update::UpdateError) -> Self {
        use median_app::update::UpdateError;
        let retryable = !matches!(
            error,
            UpdateError::DowngradeNotConfirmed(_)
                | UpdateError::AlreadyCurrent(_)
                | UpdateError::DevChannel
                | UpdateError::UnsignedBuild
                | UpdateError::BadSignature
                | UpdateError::Integrity
                | UpdateError::UnsafePath(_)
        );
        Self {
            code: IpcErrorCode::Update,
            message: error.to_string(),
            detail: None,
            retryable,
        }
    }
}

impl From<DataServiceError> for IpcError {
    fn from(error: DataServiceError) -> Self {
        Self {
            code: IpcErrorCode::Data,
            message: error.to_string(),
            detail: None,
            retryable: true,
        }
    }
}
