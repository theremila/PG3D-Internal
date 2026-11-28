use std::ptr;
use std::time::{Duration, Instant};

use crate::core::config::Config;
use crate::game::entities::{EspSnapshot, PlayerEntity};
use crate::game::runtime::GameRuntime;
use crate::il2cpp::Object;
use crate::unity::Vec3;

const PLAYER_TTL: Duration = Duration::from_millis(300);
const NAME_REFRESH: Duration = Duration::from_secs(1);
const DEFAULT_ROCKET_SPEED: f32 = 45.0;
const DEFAULT_BULLET_SPEED: f32 = f32::INFINITY;

struct TrackedPlayer {
    ptr: usize,
    last_seen: Instant,
    prev_pos: Option<Vec3>,
    prev_pos_time: Option<Instant>,
    velocity: Vec3,
    name: String,
    name_updated_at: Option<Instant>,
}

/// Zero-scan registry of active `Player_move_c` instances observed from `Player_move_c::Update`.
/// Completely avoids `UnityEngine.Object::FindObjectsOfType` scene scans.
pub struct PlayerRegistry {
    players: Vec<TrackedPlayer>,
    active_rocket_num: i32,
    active_is_bazooka: bool,
    rocket_ballistics: Vec<(i32, f32, f32)>,
}

impl Default for PlayerRegistry {
    fn default() -> Self {
        Self {
            players: Vec::with_capacity(32),
            active_rocket_num: -1,
            active_is_bazooka: false,
            rocket_ballistics: Vec::with_capacity(16),
        }
    }
}

impl PlayerRegistry {
    pub fn observe_weapon(&mut self, rocket_num: i32, is_bazooka: bool) {
        self.active_rocket_num = rocket_num;
        self.active_is_bazooka = is_bazooka;
    }

    pub fn record_rocket_ballistics(&mut self, num: i32, speed: f32, gravity: f32) {
        if let Some(entry) = self.rocket_ballistics.iter_mut().find(|e| e.0 == num) {
            entry.1 = speed;
            entry.2 = gravity;
        } else if self.rocket_ballistics.len() < 32 {
            self.rocket_ballistics.push((num, speed, gravity));
        }
    }

    fn current_ballistics(&self) -> (f32, f32) {
        if !self.active_is_bazooka {
            return (DEFAULT_BULLET_SPEED, 0.0);
        }
        if let Some(entry) = self
            .rocket_ballistics
            .iter()
            .find(|e| e.0 == self.active_rocket_num)
        {
            return (entry.1, entry.2);
        }
        (DEFAULT_ROCKET_SPEED, 0.0)
    }

    pub fn observe(&mut self, player: Object, now: Instant) {
        let addr = player as usize;
        if addr == 0 {
            return;
        }
        if let Some(entry) = self.players.iter_mut().find(|p| p.ptr == addr) {
            entry.last_seen = now;
        } else if self.players.len() < 128 {
            self.players.push(TrackedPlayer {
                ptr: addr,
                last_seen: now,
                prev_pos: None,
                prev_pos_time: None,
                velocity: Vec3::default(),
                name: String::new(),
                name_updated_at: None,
            });
        }
    }

    pub fn build_snapshot(
        &mut self,
        runtime: &GameRuntime,
        cfg: &Config,
        now: Instant,
        out: &mut EspSnapshot,
    ) {
        self.players
            .retain(|p| now.duration_since(p.last_seen) <= PLAYER_TTL);
        out.players.clear();

        let need_esp = cfg.esp.any_active();
        let need_aim = cfg.aim.enabled;
        if !need_esp && !need_aim {
            out.updated_at = Some(now);
            return;
        }

        let (Some(api), Some(sdk)) = (runtime.api(), runtime.sdk()) else {
            return;
        };
        let Some(cam) = sdk.camera.main_camera(api) else {
            return;
        };
        let Some(cam_pos) = sdk.unity.component_position(api, cam) else {
            return;
        };
        out.cam_pos = cam_pos;
        let screen_h = sdk.unity.screen_height(api);

        let local_ptr = self
            .players
            .iter()
            .find(|p| sdk.player.is_local(p.ptr as Object))
            .map(|p| p.ptr)
            .unwrap_or(0);
        let local_obj = if local_ptr == 0 {
            ptr::null_mut()
        } else {
            local_ptr as Object
        };

        // Third-person camera rays pass through the local character. Visibility
        // for firing must originate at the player's head, independently of camera distance.
        let visibility_origin = if local_obj.is_null() {
            cam_pos
        } else {
            sdk.player
                .head_position(api, &sdk.unity, local_obj)
                .or_else(|| {
                    sdk.unity
                        .component_position(api, local_obj)
                        .map(|position| position.add_y(1.5))
                })
                .unwrap_or(cam_pos)
        };

        let (proj_speed, proj_gravity) = self.current_ballistics();
        let max_dist = cfg.esp.max_distance;
        let need_name = need_esp && cfg.esp.show_name;
        let need_hp = need_esp && cfg.esp.show_health;

        for tracked in &mut self.players {
            if tracked.ptr == local_ptr {
                continue;
            }
            let obj = tracked.ptr as Object;

            if sdk.player.is_dead(api, obj) {
                continue;
            }

            let is_enemy = sdk.player.is_enemy_to(api, obj, local_obj);
            let visible_in_esp = need_esp
                && if is_enemy {
                    cfg.esp.enemies.enabled
                } else {
                    cfg.esp.teammates.enabled
                };
            let visible_in_aim = need_aim && (is_enemy || !cfg.aim.team_check);
            if !visible_in_esp && !visible_in_aim {
                continue;
            }

            let head_world = match sdk.player.head_position(api, &sdk.unity, obj) {
                Some(h) => h,
                None => match sdk.unity.component_position(api, obj) {
                    Some(p) => p.add_y(0.35),
                    None => continue,
                },
            };

            let dist = cam_pos.distance(head_world);
            if dist < 1.5 || (dist > max_dist && !visible_in_aim) {
                continue;
            }

            let motion_position = sdk.unity.component_position(api, obj).unwrap_or(head_world);
            // Track translation of the player root so head animation cannot create false lead.
            if let (Some(prev), Some(prev_t)) = (tracked.prev_pos, tracked.prev_pos_time) {
                let dt = now.duration_since(prev_t).as_secs_f32();
                if (0.004..=0.25).contains(&dt) {
                    let inst_vel = motion_position.sub(prev).scale(1.0 / dt);
                    if inst_vel.len() < 40.0 {
                        tracked.velocity = tracked.velocity.lerp(inst_vel, 0.35);
                    } else {
                        tracked.velocity = Vec3::default();
                    }
                } else if dt > 0.25 {
                    tracked.velocity = Vec3::default();
                }
            }
            tracked.prev_pos = Some(motion_position);
            tracked.prev_pos_time = Some(now);

            let body_world = head_world.add_y(-0.55);
            let lead = if cfg.aim.extrapolation {
                let seconds = (cfg.aim.extrapolation_ms / 1000.0).clamp(0.0, 0.2);
                crate::game::prediction::extrapolate(Vec3::default(), tracked.velocity, seconds)
            } else {
                Vec3::default()
            };
            let extrapolated_head = head_world.add(lead);
            let extrapolated_body = body_world.add(lead);
            let (aim_head_world, aim_body_world) = if visible_in_aim && cfg.aim.prediction {
                (
                    predict_intercept(
                        cam_pos,
                        extrapolated_head,
                        tracked.velocity,
                        proj_speed,
                        proj_gravity,
                    ),
                    predict_intercept(
                        cam_pos,
                        extrapolated_body,
                        tracked.velocity,
                        proj_speed,
                        proj_gravity,
                    ),
                )
            } else {
                (extrapolated_head, extrapolated_body)
            };

            let Some(aim_head) = sdk
                .camera
                .world_to_screen(api, cam, aim_head_world, screen_h)
            else {
                continue;
            };
            let aim_body = sdk
                .camera
                .world_to_screen(api, cam, aim_body_world, screen_h)
                .unwrap_or([aim_head[0], aim_head[1] + 12.0]);
            let box_top = sdk
                .camera
                .world_to_screen(api, cam, head_world.add_y(0.32), screen_h)
                .unwrap_or([aim_head[0], aim_head[1] - 6.0]);
            let box_bottom = sdk
                .camera
                .world_to_screen(api, cam, head_world.add_y(-1.55), screen_h)
                .unwrap_or([aim_head[0], aim_head[1] + 32.0]);

            let (health, max_health) = if need_hp {
                sdk.player.health(api, obj)
            } else {
                (100.0, 100.0)
            };

            if need_name
                && tracked
                    .name_updated_at
                    .is_none_or(|t| now.duration_since(t) >= NAME_REFRESH)
            {
                tracked.name = sdk.player.name(api, &sdk.unity, obj).unwrap_or_default();
                tracked.name_updated_at = Some(now);
            }

            let visible = if visible_in_aim && cfg.aim.vis_check {
                let layer = sdk.unity.component_layer(api, obj);
                sdk.unity
                    .is_visible(api, visibility_origin, head_world, layer)
            } else {
                true
            };

            out.players.push(PlayerEntity {
                box_top,
                box_bottom,
                aim_head,
                aim_body,
                velocity: tracked.velocity,
                aim_head_world,
                aim_body_world,
                distance: dist,
                is_enemy,
                visible,
                health,
                max_health,
                name: if need_name {
                    tracked.name.clone()
                } else {
                    String::new()
                },
            });
        }

        out.updated_at = Some(now);
    }
}

/// 2-iteration projectile intercept with optional gravity drop compensation.
fn predict_intercept(origin: Vec3, target: Vec3, vel: Vec3, speed: f32, gravity: f32) -> Vec3 {
    let mut t = (origin.distance(target) / speed).min(1.5);
    let mut pred = target.add(vel.scale(t));
    t = (origin.distance(pred) / speed).min(1.5);
    pred = target.add(vel.scale(t));
    if gravity > 0.0 {
        pred.y += 0.5 * gravity * t * t;
    }
    pred
}
