use hudhook::imgui::{Condition, Ui};

use crate::core::config::{self, AimHitbox, AimKey, AntiAimPitch, AntiAimYaw, Config, EspGroup};
use crate::core::constants::{
    AIM_FOV_MAX, AIM_FOV_MIN, AIM_SPEED_MAX, AIM_SPEED_MIN, ESP_DIST_MAX, ESP_DIST_MIN, FOV_MAX,
    FOV_MIN, MENU_POS, MENU_SIZE, PROJECT_NAME, SPEED_MULT_MAX, SPEED_MULT_MIN, SPIN_SPEED_MAX,
    SPIN_SPEED_MIN, THIRD_PERSON_MAX, THIRD_PERSON_MIN,
};

pub fn render(ui: &Ui, cfg: &mut Config) -> bool {
    let mut unload_requested = false;
    let mut opened = cfg.menu_open;

    ui.window(PROJECT_NAME)
        .opened(&mut opened)
        .size(MENU_SIZE, Condition::FirstUseEver)
        .position(MENU_POS, Condition::FirstUseEver)
        .build(|| {
            let Some(_tabs) = ui.tab_bar("tabs") else {
                return;
            };

            if let Some(_tab) = ui.tab_item("Aim") {
                ui.spacing();
                ui.checkbox("Enable Aim", &mut cfg.aim.enabled);
                if cfg.aim.enabled {
                    ui.checkbox("Auto Fire", &mut cfg.aim.auto_fire);
                    ui.checkbox("Silent Aim", &mut cfg.aim.silent_aim);
                    ui.checkbox("Draw FOV Circle", &mut cfg.aim.draw_fov);
                    ui.checkbox("Team Check", &mut cfg.aim.team_check);
                    ui.checkbox("Visibility Check", &mut cfg.aim.vis_check);
                    ui.checkbox("Projectile Prediction", &mut cfg.aim.prediction);
                    ui.checkbox("Extrapolation", &mut cfg.aim.extrapolation);
                    if cfg.aim.extrapolation {
                        ui.slider_config("Extrapolation (ms)", 0.0, 200.0)
                            .build(&mut cfg.aim.extrapolation_ms);
                    }
                    ui.separator();

                    ui.slider_config("FOV", AIM_FOV_MIN, AIM_FOV_MAX)
                        .display_format("%.0f px")
                        .build(&mut cfg.aim.fov);
                    if !cfg.aim.silent_aim {
                        ui.slider_config("Speed", AIM_SPEED_MIN, AIM_SPEED_MAX)
                            .display_format("%.0f")
                            .build(&mut cfg.aim.speed);
                    }

                    ui.separator();

                    if let Some(_combo) = ui.begin_combo("Hitbox", cfg.aim.hitbox.label()) {
                        for opt in AimHitbox::ALL {
                            let selected = cfg.aim.hitbox == opt;
                            if ui.selectable_config(opt.label()).selected(selected).build() {
                                cfg.aim.hitbox = opt;
                            }
                        }
                    }

                    if let Some(_combo) = ui.begin_combo("Aim Key", cfg.aim.key.label()) {
                        for opt in AimKey::ALL {
                            let selected = cfg.aim.key == opt;
                            if ui.selectable_config(opt.label()).selected(selected).build() {
                                cfg.aim.key = opt;
                            }
                        }
                    }
                }
            }

            if let Some(_tab) = ui.tab_item("Anti-Aim") {
                ui.spacing();
                ui.checkbox("Enable Anti-Aim", &mut cfg.anti_aim.enabled);
                if cfg.anti_aim.enabled {
                    ui.separator();

                    if let Some(_combo) = ui.begin_combo("Pitch", cfg.anti_aim.pitch.label()) {
                        for opt in AntiAimPitch::ALL {
                            let selected = cfg.anti_aim.pitch == opt;
                            if ui.selectable_config(opt.label()).selected(selected).build() {
                                cfg.anti_aim.pitch = opt;
                            }
                        }
                    }

                    if let Some(_combo) = ui.begin_combo("Yaw", cfg.anti_aim.yaw.label()) {
                        for opt in AntiAimYaw::ALL {
                            let selected = cfg.anti_aim.yaw == opt;
                            if ui.selectable_config(opt.label()).selected(selected).build() {
                                cfg.anti_aim.yaw = opt;
                            }
                        }
                    }

                    if cfg.anti_aim.yaw == AntiAimYaw::Spin {
                        ui.slider_config("Spin Speed", SPIN_SPEED_MIN, SPIN_SPEED_MAX)
                            .display_format("%.0f deg/s")
                            .build(&mut cfg.anti_aim.spin_speed);
                    }
                }
            }

            if let Some(_tab) = ui.tab_item("Weapon") {
                ui.spacing();
                ui.checkbox("No Spread", &mut cfg.weapon.no_spread);
                ui.checkbox("No Recoil", &mut cfg.weapon.no_recoil);
                ui.checkbox("X-Ray Scopes", &mut cfg.weapon.xray_scopes);
                ui.checkbox("Better Scope", &mut cfg.weapon.better_scope);
                ui.checkbox("Instant Charge", &mut cfg.weapon.instant_charge);
                ui.checkbox("Infinite Ammo", &mut cfg.weapon.infinite_ammo);
                ui.checkbox("Criticals", &mut cfg.weapon.criticals);
                ui.checkbox("Anti-Barrier", &mut cfg.weapon.anti_barrier);

                ui.separator();
                ui.text("Debuffs on Hit");
                ui.checkbox("Poison", &mut cfg.weapon.debuffs.poison);
                ui.same_line_with_pos(145.0);
                ui.checkbox("Slowdown", &mut cfg.weapon.debuffs.slowdown);
                ui.same_line_with_pos(285.0);
                ui.checkbox("Charm", &mut cfg.weapon.debuffs.charm);

                ui.checkbox("Curse", &mut cfg.weapon.debuffs.curse);
                ui.same_line_with_pos(145.0);
                ui.checkbox("Stun", &mut cfg.weapon.debuffs.stun);
                ui.same_line_with_pos(285.0);
                ui.checkbox("Lightning", &mut cfg.weapon.debuffs.lightning);
            }

            if let Some(_tab) = ui.tab_item("Player") {
                ui.spacing();
                ui.checkbox("Air Movement Boost", &mut cfg.visuals.auto_strafe);
                if cfg.visuals.auto_strafe {
                    ui.slider_config("Air Speed", 1.0, 40.0)
                        .display_format("%.1f")
                        .build(&mut cfg.visuals.air_movement_speed);
                }
                ui.checkbox("Double Jump", &mut cfg.weapon.double_jump);
                ui.checkbox("Speed Boost", &mut cfg.weapon.speed_boost);
                if cfg.weapon.speed_boost {
                    ui.slider_config("Speed", SPEED_MULT_MIN, SPEED_MULT_MAX)
                        .display_format("%.1fx")
                        .build(&mut cfg.weapon.speed_mult);
                }
                ui.separator();
                ui.checkbox("Anti-Headshot", &mut cfg.weapon.anti_headshot);
                ui.checkbox(
                    "Immunities (Fire/Bleed/Toxic/Stun)",
                    &mut cfg.weapon.immunities,
                );
            }

            if let Some(_tab) = ui.tab_item("Visuals") {
                ui.spacing();
                ui.checkbox("FOV Changer", &mut cfg.visuals.fov_enabled);
                if cfg.visuals.fov_enabled {
                    ui.slider_config("FOV", FOV_MIN, FOV_MAX)
                        .display_format("%.0f")
                        .build(&mut cfg.visuals.fov);
                }

                ui.checkbox("Third Person", &mut cfg.visuals.third_person);
                if cfg.visuals.third_person {
                    ui.slider_config("Distance", THIRD_PERSON_MIN, THIRD_PERSON_MAX)
                        .display_format("%.1fm")
                        .build(&mut cfg.visuals.third_person_dist);
                }

                ui.separator();
            }

            if let Some(_tab) = ui.tab_item("ESP") {
                ui.spacing();
                esp_group_row(ui, "Enemies", &mut cfg.esp.enemies);
                esp_group_row(ui, "Teammates", &mut cfg.esp.teammates);

                if cfg.esp.enemies.enabled || cfg.esp.teammates.enabled {
                    ui.separator();

                    ui.checkbox("Boxes", &mut cfg.esp.boxes);
                    ui.checkbox("Tracers", &mut cfg.esp.tracers);
                    ui.checkbox("Name", &mut cfg.esp.show_name);
                    ui.checkbox("Health Bar", &mut cfg.esp.show_health);
                    ui.checkbox("Distance", &mut cfg.esp.show_distance);

                    ui.separator();

                    ui.slider_config("Max Distance", ESP_DIST_MIN, ESP_DIST_MAX)
                        .display_format("%.0fm")
                        .build(&mut cfg.esp.max_distance);
                }
            }

            if let Some(_tab) = ui.tab_item("Misc") {
                ui.spacing();
                ui.checkbox("Watermark", &mut cfg.misc.watermark);
                ui.separator();
                if ui.button("Save Config") {
                    config::save(cfg);
                }
                ui.same_line();
                if ui.button("Load Config") {
                    config::reload_into(cfg);
                }
                ui.spacing();
                if ui.button("Unload") {
                    unload_requested = true;
                }
            }
        });

    cfg.menu_open = opened;
    unload_requested
}

fn esp_group_row(ui: &Ui, label: &str, group: &mut EspGroup) {
    let _id = ui.push_id(label);
    ui.color_edit4_config("##col", &mut group.color)
        .inputs(false)
        .label(false)
        .build();
    ui.same_line();
    ui.checkbox(format!("{label}##grp"), &mut group.enabled);
}
