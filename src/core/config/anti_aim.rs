use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AntiAimPitch {
    Off,
    Down,
    Up,
    Jitter,
}

impl AntiAimPitch {
    pub const ALL: [Self; 4] = [Self::Off, Self::Down, Self::Up, Self::Jitter];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Down => "Down",
            Self::Up => "Up",
            Self::Jitter => "Jitter",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AntiAimYaw {
    Off,
    Spin,
    Backward,
    Jitter,
}

impl AntiAimYaw {
    pub const ALL: [Self; 4] = [Self::Off, Self::Spin, Self::Backward, Self::Jitter];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Spin => "Spin",
            Self::Backward => "Backward",
            Self::Jitter => "Jitter",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AntiAimConfig {
    pub enabled: bool,
    pub pitch: AntiAimPitch,
    pub yaw: AntiAimYaw,
    pub spin_speed: f32,
}

impl Default for AntiAimConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            pitch: AntiAimPitch::Down,
            yaw: AntiAimYaw::Spin,
            spin_speed: 540.0,
        }
    }
}
