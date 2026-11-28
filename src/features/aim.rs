use std::time::Duration;

use hudhook::imgui::Ui;
use hudhook::windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_LBUTTON, VK_LMENU, VK_LSHIFT, VK_RBUTTON,
};

use crate::core::config::{AimKey, Config, HitboxKind};
use crate::core::constants::colors;
use crate::core::damage::{RageScore, accepts_rage_hit};
use crate::game::commands;
use crate::game::prediction;
use crate::game::snapshots;
use crate::ui::render::DrawUtil;
use crate::unity::Vec3;

const AUTO_FIRE_ANGLE_TOLERANCE_DEG: f32 = 1.5;
const MAX_SUBFRAME_COMP_SECS: f32 = 0.05;

struct AimCandidate {
    score: RageScore,
    screen_pt: Option<[f32; 2]>,
    world_pt: Vec3,
    raw_world_pt: Vec3,
    velocity: Vec3,
}

#[derive(Default)]
pub struct Aimbot;

impl Aimbot {
    pub fn render_and_tick(&mut self, ui: &Ui, cfg: &Config) {
        if !cfg.aim.enabled {
            self.reset();
            commands::set_silent_target(None);
            return;
        }

        let screen = ui.io().display_size;
        let center = [screen[0] * 0.5, screen[1] * 0.5];

        let snap = snapshots::snapshot_lock().read();
        let resolved = cfg.aim.resolve(snap.weapon_category);
        if !resolved.active {
            self.reset();
            commands::set_silent_target(None);
            return;
        }
        let aim = resolved.profile;
        let is_silent = aim.is_silent();
        let is_auto_fire = aim.is_auto_fire();

        let cam_fov_deg = if snap.cam_fov_deg > 5.0 {
            snap.cam_fov_deg
        } else {
            60.0
        };

        if resolved.draw_fov
            && let Some(radius_px) = angular_fov_to_screen_radius(aim.fov, cam_fov_deg, screen[1])
            && radius_px < screen[0] * 1.5
        {
            DrawUtil::background(ui).circle(center, radius_px, colors::AIM_FOV, 1.0);
        }

        if cfg.menu_open || !(is_auto_fire || is_key_active(aim.key)) {
            self.reset();
            commands::set_silent_target(None);
            return;
        }

        let Some(updated_at) = snap.updated_at else {
            self.reset();
            commands::set_silent_target(None);
            return;
        };
        let snap_age = updated_at.elapsed();
        if snap_age > Duration::from_millis(100) {
            self.reset();
            commands::set_silent_target(None);
            return;
        }
        let comp_secs = snap_age.as_secs_f32().min(MAX_SUBFRAME_COMP_SECS);

        let is_rage = aim.is_rage();
        let vis_check = aim.effective_vis_check();
        let max_fov = aim.fov.clamp(1.0, 180.0);
        let mut best: Option<AimCandidate> = None;

        for player in &snap.players {
            if resolved.team_check && !player.is_enemy {
                continue;
            }
            if resolved.ignore_immune && player.is_immune {
                continue;
            }
            let effective_hp = if player.health_known {
                player.health
            } else {
                f32::NAN
            };
            // Evaluate enabled hitboxes in best-to-worst priority order (Head -> Chest -> Stomach -> Legs).
            for kind in HitboxKind::ALL {
                let rank = kind.index();
                let Some(sample) = player.hitboxes[rank] else {
                    continue;
                };
                if is_rage {
                    if !accepts_rage_hit(
                        aim.auto_wall,
                        sample.visible,
                        sample.estimated_damage,
                        aim.min_damage,
                        effective_hp,
                    ) {
                        continue;
                    }
                } else if vis_check && !sample.visible {
                    continue;
                }

                // Automatically compensate exact snapshot age so moving targets stay dead-on.
                let world_pt = prediction::extrapolate(sample.world, player.velocity, comp_secs);
                let raw_world_pt =
                    prediction::extrapolate(sample.raw_world, player.velocity, comp_secs);
                let angle_deg = angle_between_deg(snap.cam_pos, snap.cam_forward, world_pt);
                if angle_deg > max_fov {
                    continue;
                }

                let score = RageScore::new(
                    sample.visible,
                    sample.estimated_damage.unwrap_or(0.0),
                    effective_hp,
                    rank,
                    angle_deg,
                );
                let is_better = match &best {
                    None => true,
                    Some(prev) if is_rage => score.is_better_than(prev.score),
                    Some(prev) => {
                        rank < prev.score.hitbox_rank
                            || (rank == prev.score.hitbox_rank && angle_deg < prev.score.angle_deg)
                    }
                };
                if is_better {
                    best = Some(AimCandidate {
                        score,
                        screen_pt: sample.screen,
                        world_pt,
                        raw_world_pt,
                        velocity: player.velocity,
                    });
                }
                if !is_rage {
                    break;
                }
            }
        }

        let Some(chosen) = best else {
            self.reset();
            commands::set_silent_target(None);
            return;
        };

        if (aim.prediction || is_silent)
            && let Some(screen_pt) = chosen.screen_pt
        {
            DrawUtil::background(ui).circle_filled(screen_pt, 3.5, colors::LEAD_MARKER);
        }

        if is_silent {
            self.reset();
            commands::set_fire_target_from_snapshot(is_auto_fire, updated_at);
            commands::set_silent_target(Some(commands::SilentTarget::new(
                snap.shot_origin,
                chosen.world_pt,
                chosen.raw_world_pt,
                chosen.velocity,
                aim.prediction,
            )));
            return;
        }

        commands::set_silent_target(None);

        commands::set_fire_target_from_snapshot(
            is_auto_fire && chosen.score.angle_deg <= AUTO_FIRE_ANGLE_TOLERANCE_DEG,
            updated_at,
        );
        commands::set_view_target(Some((
            chosen.world_pt,
            (aim.speed / 100.0).clamp(0.01, 1.0),
        )));
    }

    fn reset(&mut self) {
        commands::set_fire_target(false);
        commands::set_view_target(None);
    }
}

fn angle_between_deg(origin: Vec3, forward: Vec3, target: Vec3) -> f32 {
    let Some(dir) = target.sub(origin).normalize() else {
        return 0.0;
    };
    let Some(fwd) = forward.normalize() else {
        return 180.0;
    };
    fwd.dot(dir).clamp(-1.0, 1.0).acos().to_degrees()
}

fn angular_fov_to_screen_radius(fov_deg: f32, cam_vfov_deg: f32, screen_h: f32) -> Option<f32> {
    if fov_deg <= 0.0 || fov_deg >= 89.0 || cam_vfov_deg <= 1.0 || screen_h <= 0.0 {
        return None;
    }
    let denom = (cam_vfov_deg * 0.5).to_radians().tan();
    if denom <= 1e-4 {
        return None;
    }
    let r = (screen_h * 0.5) * (fov_deg.to_radians().tan() / denom);
    if r.is_finite() && r > 2.0 {
        Some(r)
    } else {
        None
    }
}

fn is_key_active(key: AimKey) -> bool {
    let vk = match key {
        AimKey::Always => return true,
        AimKey::Lmb => VK_LBUTTON.0 as i32,
        AimKey::Rmb => VK_RBUTTON.0 as i32,
        AimKey::Shift => VK_LSHIFT.0 as i32,
        AimKey::Alt => VK_LMENU.0 as i32,
    };
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angular_fov_matches_3d_vector_angle() {
        let origin = Vec3::default();
        let forward = Vec3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        };
        let straight = Vec3 {
            x: 0.0,
            y: 0.0,
            z: 10.0,
        };
        let right = Vec3 {
            x: 10.0,
            y: 0.0,
            z: 0.0,
        };
        let behind = Vec3 {
            x: 0.0,
            y: 0.0,
            z: -10.0,
        };

        assert!(angle_between_deg(origin, forward, straight) < 1e-3);
        assert!((angle_between_deg(origin, forward, right) - 90.0).abs() < 1e-2);
        assert!((angle_between_deg(origin, forward, behind) - 180.0).abs() < 1e-2);
    }

    #[test]
    fn screen_radius_scales_with_camera_fov() {
        let r = angular_fov_to_screen_radius(30.0, 60.0, 1080.0).unwrap();
        assert!((r - 540.0).abs() < 1e-2);
        assert!(angular_fov_to_screen_radius(120.0, 60.0, 1080.0).is_none());
    }
}
