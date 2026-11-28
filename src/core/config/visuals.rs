use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct VisualsConfig {
    pub fov_enabled: bool,
    pub fov: f32,
    pub third_person: bool,
    pub third_person_dist: f32,
    pub auto_strafe: bool,
    pub air_movement_speed: f32,
}

impl Default for VisualsConfig {
    fn default() -> Self {
        Self {
            fov_enabled: false,
            fov: 90.0,
            third_person: false,
            third_person_dist: 3.5,
            auto_strafe: false,
            air_movement_speed: 40.0,
        }
    }
}
