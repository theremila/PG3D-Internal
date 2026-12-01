use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerConfig {
    #[serde(alias = "auto_strafe")]
    pub air_strafe: bool,
    #[serde(alias = "air_movement_speed")]
    pub air_speed: f32,
    pub double_jump: bool,
    pub infinite_jump: bool,
    pub speed_boost: bool,
    pub speed_mult: f32,
    pub anti_headshot: bool,
    pub immunities: bool,
}

impl Default for PlayerConfig {
    fn default() -> Self {
        Self {
            air_strafe: false,
            air_speed: 40.0,
            double_jump: false,
            infinite_jump: false,
            speed_boost: false,
            speed_mult: 1.5,
            anti_headshot: false,
            immunities: false,
        }
    }
}

impl PlayerConfig {
    pub const fn any_weapon_attr_active(&self) -> bool {
        self.double_jump || self.speed_boost || self.anti_headshot || self.immunities
    }
}
