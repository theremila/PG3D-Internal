mod geometry;
use geometry::{angle_between_deg, angular_fov_to_screen_radius};

use std::time::Duration;

use hudhook::imgui::Ui;
use hudhook::windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_LBUTTON, VK_LMENU, VK_LSHIFT, VK_RBUTTON,
};

use crate::core::config::{AimKey, Config, HitboxKind};
use crate::core::constants::colors;
use crate::core::damage::{RageScore, accepts_rage_hit, planned_shot_damage};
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
    acceleration: Vec3,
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
            if !aim.targets.allows(player.kind) {
                continue;
            }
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
            let min_damage = crate::core::damage::effective_min_damage(
                aim.min_damage,
                std::array::from_fn(|index| {
                    player.hitboxes[index]?;
                    snap.weapon_damage.estimate(
                        player.kind == crate::core::target_kind::TargetKind::Player
                            && index == HitboxKind::Head.index(),
                        Some(Default::default()),
                    )
                }),
            );
            for kind in HitboxKind::ALL {
                let rank = kind.index();
                let Some(sample) = player.hitboxes[rank] else {
                    continue;
                };
                let shot_damage = planned_shot_damage(
                    sample.estimated_damage,
                    effective_hp,
                    aim.two_shot_kill && cfg.weapon.double_tap && snap.double_tap_available,
                );
                if is_rage {
                    if !accepts_rage_hit(
                        aim.auto_wall,
                        sample.visible,
                        shot_damage,
                        min_damage,
                        effective_hp,
                    ) {
                        continue;
                    }
                } else if vis_check && !sample.visible {
                    continue;
                }

                let world_pt = prediction::extrapolate_accelerated(
                    sample.world,
                    player.velocity,
                    player.acceleration,
                    comp_secs,
                );
                let raw_world_pt = prediction::extrapolate_accelerated(
                    sample.raw_world,
                    player.velocity,
                    player.acceleration,
                    comp_secs,
                );
                let angle_deg = angle_between_deg(snap.cam_pos, snap.cam_forward, world_pt);
                if angle_deg > max_fov {
                    continue;
                }

                let score = RageScore::new(
                    sample.visible,
                    shot_damage.unwrap_or(0.0),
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
                        acceleration: player.acceleration,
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
                chosen.acceleration,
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
