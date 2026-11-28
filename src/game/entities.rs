use std::time::Instant;

use crate::unity::Vec3;

#[derive(Debug, Clone)]
pub struct PlayerEntity {
    pub box_top: [f32; 2],
    pub box_bottom: [f32; 2],
    pub aim_head: [f32; 2],
    pub aim_body: [f32; 2],
    pub velocity: Vec3,
    pub aim_head_world: Vec3,
    pub aim_body_world: Vec3,
    pub distance: f32,
    pub is_enemy: bool,
    pub visible: bool,
    pub health: f32,
    pub max_health: f32,
    pub name: String,
}

#[derive(Default)]
pub struct EspSnapshot {
    pub players: Vec<PlayerEntity>,
    pub cam_pos: Vec3,
    pub updated_at: Option<Instant>,
}
