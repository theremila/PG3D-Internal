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

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct AntiAimConfig {
    pub enabled: bool,
    pub pitch: AntiAimPitch,
    pub yaw: AntiAimYaw,
    pub spin_speed: f32,
}

impl AntiAimConfig {
    /// Computes `(pitch_deg, yaw_deg)` for the current frame, or `None` when disabled.
    pub fn angles(&self, elapsed_secs: f32, jitter_flip: bool) -> Option<(f32, f32)> {
        if !self.enabled {
            return None;
        }
        let pitch = match self.pitch {
            AntiAimPitch::Off => 0.0,
            AntiAimPitch::Down => 89.0,
            AntiAimPitch::Up => -89.0,
            AntiAimPitch::Jitter => {
                if jitter_flip {
                    89.0
                } else {
                    -89.0
                }
            }
        };
        let yaw = match self.yaw {
            AntiAimYaw::Off => 0.0,
            AntiAimYaw::Spin => (elapsed_secs * self.spin_speed).rem_euclid(360.0),
            AntiAimYaw::Backward => 180.0,
            AntiAimYaw::Jitter => {
                if jitter_flip {
                    135.0
                } else {
                    225.0
                }
            }
        };
        Some((pitch, yaw))
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angles_respect_enabled_and_jitter_modes() {
        let mut cfg = AntiAimConfig::default();
        assert!(cfg.angles(1.0, false).is_none());

        cfg.enabled = true;
        cfg.pitch = AntiAimPitch::Jitter;
        cfg.yaw = AntiAimYaw::Jitter;
        assert_eq!(cfg.angles(0.0, false), Some((-89.0, 225.0)));
        assert_eq!(cfg.angles(0.0, true), Some((89.0, 135.0)));

        cfg.pitch = AntiAimPitch::Down;
        cfg.yaw = AntiAimYaw::Spin;
        cfg.spin_speed = 360.0;
        let (p, y) = cfg.angles(1.25, false).unwrap();
        assert_eq!(p, 89.0);
        assert!((y - 90.0).abs() < 1e-3);
    }
}
