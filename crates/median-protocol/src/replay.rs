use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplayEnvelope {
    pub ts_ms: u64,
    pub event: ReplayEvent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "paylaod", rename_all = "snake_case")]
pub enum ReplayEvent {
    SessionStarted {
        revision: String,
    },
    GameStateChanged {
        state: String,
    },
    OcrBatchProcessed {
        duration_ms: u32,
        items: Vec<String>,
        min_confidence: f32,
        snapshot_file: Option<String>,
    },
    UserActions {
        action: String,
    },
}
