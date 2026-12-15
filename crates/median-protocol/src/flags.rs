use median_domain::flags::FeatureFlag;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FlagsSnapshot {
    pub flags: Vec<FeatureFlag>,
}
