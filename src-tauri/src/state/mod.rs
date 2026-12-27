use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PresetId {
    Normal,
    Cinema,
    MaxBoost,
}

impl Default for PresetId {
    fn default() -> Self {
        Self::Normal
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioState {
    pub volume: u16,
    pub muted: bool,
    pub voice_clarity: bool,
    pub limiter_enabled: bool,
    pub active_preset: PresetId,
    pub autostart: bool,
}

impl Default for AudioState {
    fn default() -> Self {
        Self {
            volume: 100,
            muted: false,
            voice_clarity: false,
            limiter_enabled: true,
            active_preset: PresetId::Normal,
            autostart: false,
        }
    }
}
