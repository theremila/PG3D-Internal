use crate::core::constants::colors;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct EspGroup {
    pub enabled: bool,
    pub color: [f32; 4],
}

impl Default for EspGroup {
    fn default() -> Self {
        Self::new(colors::ENEMY)
    }
}

impl EspGroup {
    pub const fn new(color: [f32; 4]) -> Self {
        Self {
            enabled: false,
            color,
        }
    }

    pub fn tracer_color(&self) -> [f32; 4] {
        [
            self.color[0],
            self.color[1],
            self.color[2],
            self.color[3] * 0.6,
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct EspConfig {
    pub enemies: EspGroup,
    pub teammates: EspGroup,
    pub boxes: bool,
    pub tracers: bool,
    pub show_name: bool,
    pub show_health: bool,
    pub show_distance: bool,
    pub max_distance: f32,
}

impl Default for EspConfig {
    fn default() -> Self {
        Self {
            enemies: EspGroup::new(colors::ENEMY),
            teammates: EspGroup::new(colors::TEAMMATE),
            boxes: true,
            tracers: false,
            show_name: true,
            show_health: true,
            show_distance: true,
            max_distance: 250.0,
        }
    }
}

impl EspConfig {
    pub fn any_active(&self) -> bool {
        (self.enemies.enabled || self.teammates.enabled)
            && (self.boxes
                || self.tracers
                || self.show_name
                || self.show_health
                || self.show_distance)
    }
}
