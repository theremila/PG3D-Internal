use std::time::Duration;

use hudhook::imgui::Ui;
use hudhook::windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_LBUTTON, VK_LMENU, VK_LSHIFT, VK_RBUTTON,
};

use crate::core::config::{AimHitbox, AimKey, Config};
use crate::core::constants::colors;
use crate::game::commands;
use crate::game::snapshots;
use crate::ui::render::DrawUtil;
use crate::unity::Vec3;

#[derive(Default)]
pub struct Aimbot;

impl Aimbot {
    pub fn render_and_tick(&mut self, ui: &Ui, cfg: &Config) {
        let aim = &cfg.aim;
        if !aim.enabled {
            self.reset();
            commands::set_silent_target(None);
            return;
        }

        let screen = ui.io().display_size;
        let center = [screen[0] * 0.5, screen[1] * 0.5];

        if aim.draw_fov {
            DrawUtil::background(ui).circle(center, aim.fov, colors::AIM_FOV, 1.0);
        }

        if cfg.menu_open || !(aim.auto_fire || is_key_active(aim.key)) {
            self.reset();
            commands::set_silent_target(None);
            return;
        }

        let snap = snapshots::snapshot_lock().read();
        if snap
            .updated_at
            .is_none_or(|t| t.elapsed() > Duration::from_millis(250))
        {
            self.reset();
            commands::set_silent_target(None);
            return;
        }

        let fov_sq = aim.fov * aim.fov;
        let mut best_target: Option<([f32; 2], Vec3)> = None;
        let mut best_dist_sq = fov_sq;

        for player in &snap.players {
            if aim.team_check && !player.is_enemy {
                continue;
            }
            if aim.vis_check && !player.visible {
                continue;
            }

            let (screen_pt, mut world_pt) = match aim.hitbox {
                AimHitbox::Head => (player.aim_head, player.aim_head_world),
                AimHitbox::Body => (player.aim_body, player.aim_body_world),
                AimHitbox::Nearest => {
                    let dh = dist_sq(center, player.aim_head);
                    let db = dist_sq(center, player.aim_body);
                    if dh <= db {
                        (player.aim_head, player.aim_head_world)
                    } else {
                        (player.aim_body, player.aim_body_world)
                    }
                }
            };

            if aim.extrapolation
                && let Some(updated) = snap.updated_at
            {
                world_pt = crate::game::prediction::extrapolate(
                    world_pt,
                    player.velocity,
                    updated.elapsed().as_secs_f32(),
                );
            }

            let d_sq = dist_sq(center, screen_pt);
            if d_sq < best_dist_sq {
                best_dist_sq = d_sq;
                best_target = Some((screen_pt, world_pt));
            }
        }

        let Some((target, target_world)) = best_target else {
            self.reset();
            commands::set_silent_target(None);
            return;
        };

        if aim.prediction || aim.silent_aim {
            DrawUtil::background(ui).circle_filled(target, 3.5, colors::LEAD_MARKER);
        }

        if aim.silent_aim {
            self.reset();
            commands::set_fire_target(aim.auto_fire);
            commands::set_silent_target(Some((snap.cam_pos, target_world)));
            return;
        }

        commands::set_silent_target(None);

        commands::set_fire_target(aim.auto_fire && dist_sq(center, target) <= 36.0);
        commands::set_view_target(Some((target_world, (aim.speed / 100.0).clamp(0.01, 1.0))));
    }

    fn reset(&mut self) {
        commands::set_fire_target(false);
        commands::set_view_target(None);
    }
}

fn dist_sq(a: [f32; 2], b: [f32; 2]) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    dx * dx + dy * dy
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
