use crate::core::config::Config;
use crate::core::constants::{AIR_SPEED_MAX, AIR_SPEED_MIN, SPEED_MULT_MAX, SPEED_MULT_MIN};
use hudhook::imgui::Ui;

pub(super) fn render_player_tab(ui: &Ui, cfg: &mut Config) {
    ui.spacing();
    ui.checkbox("Air Strafe", &mut cfg.player.air_strafe);
    if cfg.player.air_strafe {
        ui.slider_config("Air Speed", AIR_SPEED_MIN, AIR_SPEED_MAX)
            .display_format("%.1f")
            .build(&mut cfg.player.air_speed);
    }
    ui.checkbox("Double Jump", &mut cfg.player.double_jump);
    ui.checkbox("Infinite Jump", &mut cfg.player.infinite_jump);
    ui.checkbox("Speed Boost", &mut cfg.player.speed_boost);
    if cfg.player.speed_boost {
        ui.slider_config("Speed Multiplier", SPEED_MULT_MIN, SPEED_MULT_MAX)
            .display_format("%.1fx")
            .build(&mut cfg.player.speed_mult);
    }
    ui.separator();
    ui.checkbox("Anti-Headshot", &mut cfg.player.anti_headshot);
    ui.checkbox("Status Immunities", &mut cfg.player.immunities);
}
