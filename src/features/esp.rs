use std::time::Duration;

use hudhook::imgui::Ui;

use crate::core::config::Config;
use crate::core::constants::colors;
use crate::game::snapshots;
use crate::ui::render::DrawUtil;

pub fn render(ui: &Ui, cfg: &Config) {
    let esp = &cfg.esp;
    if !esp.any_active() {
        return;
    }

    let snap = snapshots::snapshot_lock().read();
    if snap
        .updated_at
        .is_none_or(|t| t.elapsed() > Duration::from_millis(500))
    {
        return;
    }

    let screen = ui.io().display_size;
    let draw = DrawUtil::background(ui);

    for player in &snap.players {
        if !player.on_screen || player.distance > esp.max_distance {
            continue;
        }

        let group = if player.is_enemy {
            &esp.enemies
        } else {
            &esp.teammates
        };
        if !group.enabled {
            continue;
        }

        if esp.tracers {
            draw.tracer(screen, player.box_bottom, group.tracer_color(), 1.0);
        }

        let h = (player.box_bottom[1] - player.box_top[1])
            .abs()
            .clamp(14.0, 280.0);
        let w = h * 0.55;
        let cx = (player.box_top[0] + player.box_bottom[0]) * 0.5;
        let min = [cx - w * 0.5, player.box_bottom[1] - h];
        let max = [cx + w * 0.5, player.box_bottom[1]];

        if esp.boxes {
            draw.rect(min, max, group.color, 1.2);
        }

        if esp.show_health {
            let frac = player.health / player.max_health.max(1.0);
            draw.health_bar(min, h, frac);
        }

        if esp.show_name && !player.name.is_empty() {
            draw.text_outlined([min[0], min[1] - 15.0], colors::TEXT, &player.name);
        }

        if esp.show_distance {
            draw.text_outlined(
                [min[0], max[1] + 2.0],
                colors::TEXT,
                &format!("{:.0}m", player.distance),
            );
        }
    }
}
