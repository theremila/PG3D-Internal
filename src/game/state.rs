use std::ptr;
use std::time::{Duration, Instant};

use crate::core::config::{AimProfile, Config, HitboxKind, ResolvedAim};
use crate::core::damage::{ShotPath, WallPenetration, WeaponDamageProfile};
use crate::core::diagnostics::{self, DiagChannel};
use crate::game::entities::{EspSnapshot, HitboxPoint, PlayerEntity};
use crate::game::prediction;
use crate::game::runtime::GameRuntime;
use crate::il2cpp::{Il2CppApi, Object};
use crate::sdk::Pg3dSdk;
use crate::sdk::unity::{ShotQuery, TraceOptions};
use crate::unity::Vec3;

const PLAYER_TTL: Duration = Duration::from_millis(300);
const NAME_REFRESH: Duration = Duration::from_secs(1);
const DEFAULT_ROCKET_SPEED: f32 = 45.0;
const DEFAULT_BULLET_SPEED: f32 = f32::INFINITY;

/// Vertical offsets relative to the exact `headCollider.bounds.center` in best-to-worst order.
const HITBOX_Y_OFFSETS: [f32; 4] = [0.0, -0.48, -0.88, -1.32];

struct TrackedPlayer {
    ptr: usize,
    last_seen: Instant,
    prev_pos: Option<Vec3>,
    prev_pos_time: Option<Instant>,
    velocity: Vec3,
    name: String,
    name_updated_at: Option<Instant>,
}

impl TrackedPlayer {
    fn update_velocity(&mut self, position: Vec3, now: Instant) {
        if let (Some(prev), Some(prev_t)) = (self.prev_pos, self.prev_pos_time) {
            let dt = now.duration_since(prev_t).as_secs_f32();
            if (0.004..=0.25).contains(&dt) {
                let inst_vel = position.sub(prev).scale(1.0 / dt);
                self.velocity = if inst_vel.len() < 40.0 {
                    self.velocity.lerp(inst_vel, 0.35)
                } else {
                    Vec3::default()
                };
            } else if dt > 0.25 {
                self.velocity = Vec3::default();
            }
        }
        self.prev_pos = Some(position);
        self.prev_pos_time = Some(now);
    }

    fn refresh_name(&mut self, api: &Il2CppApi, sdk: &Pg3dSdk, obj: Object, now: Instant) {
        let stale = self
            .name_updated_at
            .is_none_or(|t| now.duration_since(t) >= NAME_REFRESH);
        if stale {
            self.name = sdk.player.name(api, &sdk.unity, obj).unwrap_or_default();
            self.name_updated_at = Some(now);
        }
    }
}

/// Immutable per-frame context shared across all player rows during snapshot construction.
struct SnapshotCtx<'a> {
    api: &'a Il2CppApi,
    sdk: &'a Pg3dSdk,
    cfg: &'a Config,
    cam: Object,
    cam_pos: Vec3,
    shot_origin: Vec3,
    screen_h: f32,
    local_ptr: usize,
    local_obj: Object,
    local_root: Option<Object>,
    aim_resolved: ResolvedAim,
    weapon_damage: WeaponDamageProfile,
    proj_speed: f32,
    proj_gravity: f32,
    bullet_mask: Option<i32>,
    trace_opts: TraceOptions,
    need_esp: bool,
    need_name: bool,
    need_hp: bool,
    need_vis: bool,
    any_hitbox_selected: bool,
}

impl<'a> SnapshotCtx<'a> {
    fn build_player(&self, tracked: &mut TrackedPlayer, now: Instant) -> Option<PlayerEntity> {
        if tracked.ptr == self.local_ptr {
            return None;
        }
        let obj = tracked.ptr as Object;
        if self.sdk.player.is_dead(self.api, obj) {
            return None;
        }

        let is_enemy = self.sdk.player.is_enemy_to(self.api, obj, self.local_obj);
        let visible_in_esp = self.need_esp
            && if is_enemy {
                self.cfg.esp.enemies.enabled
            } else {
                self.cfg.esp.teammates.enabled
            };
        let visible_in_aim =
            self.aim_resolved.active && (is_enemy || !self.aim_resolved.team_check);
        if !visible_in_esp && !visible_in_aim {
            return None;
        }

        let head_world = self
            .sdk
            .player
            .head_position(self.api, &self.sdk.unity, obj)
            .or_else(|| {
                self.sdk
                    .unity
                    .component_position(self.api, obj)
                    .map(|p| p.add_y(0.55))
            })?;

        let dist = self.cam_pos.distance(head_world);
        if dist < 1.5 || (dist > self.cfg.esp.max_distance && !visible_in_aim) {
            return None;
        }

        // Track translation of the player root so head animation cannot create false lead.
        let motion_pos = self
            .sdk
            .unity
            .component_position(self.api, obj)
            .unwrap_or(head_world);
        tracked.update_velocity(motion_pos, now);

        let is_immune = visible_in_aim
            && self.aim_resolved.ignore_immune
            && self.sdk.player.is_immune(self.api, obj);

        let hitboxes = if visible_in_aim && !is_immune {
            self.sample_hitboxes(obj, head_world, tracked.velocity)
        } else {
            [None; 4]
        };

        let head_screen =
            self.sdk
                .camera
                .world_to_screen(self.api, self.cam, head_world, self.screen_h);
        let on_screen = head_screen.is_some();
        if !on_screen && !visible_in_aim {
            return None;
        }

        let fallback = head_screen.unwrap_or([0.0, 0.0]);
        let box_top = self
            .sdk
            .camera
            .world_to_screen(self.api, self.cam, head_world.add_y(0.24), self.screen_h)
            .unwrap_or([fallback[0], fallback[1] - 6.0]);
        let box_bottom = self
            .sdk
            .camera
            .world_to_screen(self.api, self.cam, head_world.add_y(-1.60), self.screen_h)
            .unwrap_or([fallback[0], fallback[1] + 32.0]);

        let (health, max_health, health_known) = if self.need_hp {
            self.sdk.player.health(self.api, obj)
        } else {
            (100.0, 100.0, false)
        };

        if self.need_name {
            tracked.refresh_name(self.api, self.sdk, obj, now);
        }

        Some(PlayerEntity {
            on_screen,
            box_top,
            box_bottom,
            hitboxes,
            velocity: tracked.velocity,
            distance: dist,
            is_enemy,
            is_immune,
            health,
            health_known,
            max_health,
            name: if self.need_name {
                tracked.name.clone()
            } else {
                String::new()
            },
        })
    }

    fn sample_hitboxes(
        &self,
        obj: Object,
        head_world: Vec3,
        velocity: Vec3,
    ) -> [Option<HitboxPoint>; 4] {
        let profile = self.aim_resolved.profile;
        let uses_min_dmg = profile.uses_min_damage();
        let target_root = self.sdk.unity.component_transform(self.api, obj);
        let absorption = if uses_min_dmg {
            self.sdk
                .player
                .absorption_scale(self.api, obj, self.weapon_damage.ignores_barriers)
                .or_else(|| {
                    diagnostics::record(DiagChannel::ShotTrace, || {
                        "target absorption calculation unavailable".into()
                    });
                    None
                })
        } else {
            None
        };
        let target_headshot = if uses_min_dmg {
            self.sdk
                .weapon
                .target_headshot_scale(self.sdk.player.current_weapon(obj))
        } else {
            1.0
        };

        let mut hitboxes: [Option<HitboxPoint>; 4] = [None; 4];
        for kind in HitboxKind::ALL {
            if !self.hitbox_enabled(profile, kind) {
                continue;
            }
            let idx = kind.index();
            let raw_world = head_world.add_y(HITBOX_Y_OFFSETS[idx]);
            let aim_world = if profile.prediction {
                prediction::predict_intercept(
                    self.shot_origin,
                    raw_world,
                    velocity,
                    self.proj_speed,
                    self.proj_gravity,
                )
            } else {
                raw_world
            };
            let path = if self.need_vis {
                self.sdk.unity.shot_path(
                    self.api,
                    ShotQuery {
                        from: self.shot_origin,
                        to: raw_world,
                        mask: self.bullet_mask,
                        local_root: self.local_root,
                        target_root,
                        opts: self.trace_opts,
                    },
                )
            } else {
                Some(ShotPath::default())
            };
            let visible = path.is_some_and(ShotPath::is_visible);
            let estimated_damage = if uses_min_dmg {
                self.weapon_damage
                    .estimate(kind == HitboxKind::Head, path)
                    .zip(absorption)
                    .map(|(damage, scale)| {
                        let hs_defense = if kind == HitboxKind::Head {
                            target_headshot
                        } else {
                            1.0
                        };
                        damage * scale * hs_defense
                    })
            } else {
                None
            };
            let screen =
                self.sdk
                    .camera
                    .world_to_screen(self.api, self.cam, aim_world, self.screen_h);
            hitboxes[idx] = Some(HitboxPoint {
                screen,
                world: aim_world,
                raw_world,
                visible,
                estimated_damage,
            });
        }
        hitboxes
    }

    const fn hitbox_enabled(&self, profile: AimProfile, kind: HitboxKind) -> bool {
        if self.any_hitbox_selected {
            profile.hitboxes.is_enabled(kind)
        } else {
            matches!(kind, HitboxKind::Head)
        }
    }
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
        if let Some(entry) = self
            .rocket_ballistics
            .iter()
            .find(|e| e.0 == self.active_rocket_num)
        {
            return (entry.1, entry.2);
        }
        if self.active_is_bazooka {
            (DEFAULT_ROCKET_SPEED, 0.0)
        } else {
            (DEFAULT_BULLET_SPEED, 0.0)
        }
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
        let Some(cam_tr) = sdk.unity.component_transform(api, cam) else {
            return;
        };
        let Some(cam_pos) = sdk.unity.transform_position(api, cam_tr) else {
            return;
        };

        out.cam_pos = cam_pos;
        out.cam_forward = sdk
            .unity
            .transform_rotation(api, cam_tr)
            .map(|q| q.forward())
            .unwrap_or(Vec3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            });
        out.cam_fov_deg = sdk.camera.field_of_view(api, cam);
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

        let shot_origin = resolve_shot_origin(api, sdk, local_obj, cam_pos);
        out.shot_origin = shot_origin;

        let active_weapon = (!local_obj.is_null())
            .then(|| sdk.player.current_weapon(local_obj))
            .flatten();
        let weapon_category = active_weapon.and_then(|w| sdk.weapon.category(w));
        out.weapon_category = weapon_category;

        let aim_resolved = cfg.aim.resolve(weapon_category);
        let aim_profile = aim_resolved.profile;
        out.weapon_damage = if need_aim {
            active_weapon
                .map(|w| sdk.weapon.damage_profile(api, w))
                .unwrap_or_default()
        } else {
            Default::default()
        };

        let (proj_speed, proj_gravity) = self.current_ballistics();
        let ctx = SnapshotCtx {
            api,
            sdk,
            cfg,
            cam,
            cam_pos,
            shot_origin,
            screen_h,
            local_ptr,
            local_obj,
            local_root: (!local_obj.is_null())
                .then(|| sdk.unity.component_transform(api, local_obj))
                .flatten(),
            aim_resolved,
            weapon_damage: out.weapon_damage,
            proj_speed,
            proj_gravity,
            bullet_mask: sdk.player.bullet_raycast_mask(api),
            trace_opts: TraceOptions {
                allow_wallbang: aim_profile.allows_wallbang()
                    && out.weapon_damage.penetration != WallPenetration::None,
                ignores_barriers: out.weapon_damage.ignores_barriers,
                ignores_charge_shields: out.weapon_damage.ignores_charge_shields,
            },
            need_esp,
            need_name: need_esp && cfg.esp.show_name,
            need_hp: (need_esp && cfg.esp.show_health)
                || (aim_resolved.active && aim_profile.uses_min_damage()),
            need_vis: aim_profile.effective_vis_check() || aim_profile.uses_min_damage(),
            any_hitbox_selected: aim_profile.hitboxes.any_enabled(),
        };

        for tracked in &mut self.players {
            if let Some(entity) = ctx.build_player(tracked, now) {
                out.players.push(entity);
            }
        }
        out.updated_at = Some(now);
    }
}

/// Third-person camera rays pass through the local character, so visibility and
/// projectile flight time originate from the local head/muzzle instead.
fn resolve_shot_origin(api: &Il2CppApi, sdk: &Pg3dSdk, local_obj: Object, cam_pos: Vec3) -> Vec3 {
    if local_obj.is_null() {
        return cam_pos;
    }
    sdk.player
        .head_position(api, &sdk.unity, local_obj)
        .or_else(|| {
            sdk.unity
                .component_position(api, local_obj)
                .map(|p| p.add_y(1.5))
        })
        .unwrap_or(cam_pos)
}
