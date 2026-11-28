use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MiscConfig {
    pub watermark: bool,
}

impl Default for MiscConfig {
    fn default() -> Self {
        Self { watermark: true }
    }
}
