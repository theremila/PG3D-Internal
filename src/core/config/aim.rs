use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AimHitbox {
    Head,
    Body,
    Nearest,
}

impl AimHitbox {
    pub const ALL: [Self; 3] = [Self::Head, Self::Body, Self::Nearest];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Head => "Head",
            Self::Body => "Body",
            Self::Nearest => "Nearest",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AimKey {
    Lmb,
    Rmb,
    Shift,
    Alt,
    Always,
}

impl AimKey {
    pub const ALL: [Self; 5] = [Self::Rmb, Self::Lmb, Self::Shift, Self::Alt, Self::Always];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Lmb => "Left Mouse",
            Self::Rmb => "Right Mouse",
            Self::Shift => "Left Shift",
            Self::Alt => "Left Alt",
            Self::Always => "Always",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AimConfig {
    pub enabled: bool,
    pub silent_aim: bool,
    pub auto_fire: bool,
    pub fov: f32,
    pub speed: f32,
    pub hitbox: AimHitbox,
    pub key: AimKey,
    pub draw_fov: bool,
    pub team_check: bool,
    pub vis_check: bool,
    pub prediction: bool,
    pub extrapolation: bool,
    pub extrapolation_ms: f32,
}

impl Default for AimConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            silent_aim: false,
            auto_fire: false,
            fov: 120.0,
            speed: 25.0,
            hitbox: AimHitbox::Head,
            key: AimKey::Rmb,
            draw_fov: true,
            team_check: true,
            vis_check: true,
            prediction: true,
            extrapolation: false,
            extrapolation_ms: 50.0,
        }
    }
}
