use std::sync::atomic::{AtomicUsize, Ordering};

use hudhook::imgui::{Condition, Ui};

use crate::core::config::{
    self, AimKey, AimMode, AimProfile, AntiAimPitch, AntiAimYaw, Config, EspGroup, HitboxKind,
    WeaponCategory,
};
use crate::core::constants::{
    AIM_FOV_MAX, AIM_FOV_MIN, AIM_SPEED_MAX, AIM_SPEED_MIN, AIR_SPEED_MAX, AIR_SPEED_MIN,
    AUTO_FIRE_DELAY_MAX, AUTO_FIRE_DELAY_MIN, ESP_DIST_MAX, ESP_DIST_MIN, FOV_MAX, FOV_MIN,
    MENU_POS, MENU_SIZE, PROJECT_NAME, RAGE_MIN_DAMAGE_MAX, RAGE_MIN_DAMAGE_MIN, SPEED_MULT_MAX,
    SPEED_MULT_MIN, SPIN_SPEED_MAX, SPIN_SPEED_MIN, THIRD_PERSON_MAX, THIRD_PERSON_MIN,
};
use crate::game::snapshots;

// 0 = Global, 1..=6 = WeaponCategory (index + 1)
static SELECTED_AIM_PROFILE: AtomicUsize = AtomicUsize::new(0);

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
                render_aim_tab(ui, cfg);
            }
            if let Some(_tab) = ui.tab_item("Anti-Aim") {
                render_anti_aim_tab(ui, cfg);
            }
            if let Some(_tab) = ui.tab_item("Weapon") {
                render_weapon_tab(ui, cfg);
            }
            if let Some(_tab) = ui.tab_item("Player") {
                render_player_tab(ui, cfg);
            }
            if let Some(_tab) = ui.tab_item("Visuals") {
                render_visuals_tab(ui, cfg);
            }
            if let Some(_tab) = ui.tab_item("ESP") {
                render_esp_tab(ui, cfg);
            }
            if let Some(_tab) = ui.tab_item("Misc") {
                unload_requested = render_misc_tab(ui, cfg);
            }
        });

    cfg.menu_open = opened;
    unload_requested
}

fn render_aim_tab(ui: &Ui, cfg: &mut Config) {
    ui.spacing();
    ui.checkbox("Enable Aim", &mut cfg.aim.enabled);
    if !cfg.aim.enabled {
        return;
    }

    let (active_slot, wd) = {
        let snap = snapshots::snapshot_lock().read();
        (snap.weapon_category, snap.weapon_damage)
    };
    if let Some(slot) = active_slot {
        ui.same_line();
        let tag = if cfg.aim.weapon_profiles[slot.index()].override_enabled {
            "Override"
        } else {
            "Global"
        };
        ui.text_disabled(format!("({} - {})", slot.label(), tag));
    }
    if wd.base_damage > 0.0 {
        ui.text_disabled(format!(
            "Damage: {:.0} body / {:.0} head | {}",
            wd.base_damage,
            wd.base_damage * wd.headshot_mult,
            wd.penetration.label(),
        ));
    }

    let selected_idx = render_weapon_profile_selector(ui, &cfg.aim);
    ui.separator();

    if selected_idx == 0 {
        render_aim_profile_controls(ui, &mut cfg.aim.global);
    } else if let Some(&cat) = WeaponCategory::ALL.get(selected_idx - 1) {
        render_weapon_override_controls(ui, &mut cfg.aim, cat);
    }

    ui.separator();
    ui.checkbox("Draw FOV", &mut cfg.aim.draw_fov);
    ui.checkbox("Team Check", &mut cfg.aim.team_check);
    ui.checkbox("Ignore Immune", &mut cfg.aim.ignore_immune);
}

fn render_weapon_profile_selector(ui: &Ui, aim: &config::AimConfig) -> usize {
    let mut selected_idx = SELECTED_AIM_PROFILE.load(Ordering::Relaxed);
    let preview = if selected_idx == 0 {
        "Global".to_owned()
    } else if let Some(cat) = WeaponCategory::ALL.get(selected_idx - 1) {
        if aim.weapon_profiles[cat.index()].override_enabled {
            format!("{} [Override]", cat.label())
        } else {
            format!("{} (Global)", cat.label())
        }
    } else {
        selected_idx = 0;
        "Global".to_owned()
    };

    if let Some(_combo) = ui.begin_combo("Weapon Profile", &preview) {
        if ui
            .selectable_config("Global")
            .selected(selected_idx == 0)
            .build()
        {
            selected_idx = 0;
        }
        for cat in WeaponCategory::ALL {
            let idx = cat.index() + 1;
            let label = if aim.weapon_profiles[cat.index()].override_enabled {
                format!("{} [Override]", cat.label())
            } else {
                cat.label().to_owned()
            };
            if ui
                .selectable_config(&label)
                .selected(selected_idx == idx)
                .build()
            {
                selected_idx = idx;
            }
        }
        SELECTED_AIM_PROFILE.store(selected_idx, Ordering::Relaxed);
    }
    selected_idx
}

fn render_weapon_override_controls(ui: &Ui, aim: &mut config::AimConfig, cat: WeaponCategory) {
    let was_enabled = aim.weapon_profiles[cat.index()].override_enabled;
    ui.checkbox(
        "Override Global",
        &mut aim.weapon_profiles[cat.index()].override_enabled,
    );
    ui.same_line();
    if ui.button("Copy Global") {
        aim.copy_global_to(cat);
    }

    let is_enabled = aim.weapon_profiles[cat.index()].override_enabled;
    if is_enabled && !was_enabled {
        let ov = &aim.weapon_profiles[cat.index()];
        if !ov.disable_aim
            && ov.profile.fov == AimProfile::default().fov
            && ov.profile.mode == AimMode::Legit
            && !ov.profile.silent_aim
            && !ov.profile.auto_fire
        {
            aim.copy_global_to(cat);
        }
    }

    if !is_enabled {
        ui.text_disabled("Using Global settings for this weapon slot.");
        return;
    }

    let ov = &mut aim.weapon_profiles[cat.index()];
    ui.checkbox("Disable for Slot", &mut ov.disable_aim);
    if !ov.disable_aim {
        ui.separator();
        render_aim_profile_controls(ui, &mut ov.profile);
    }
}

fn render_aim_profile_controls(ui: &Ui, profile: &mut AimProfile) {
    enum_combo(ui, "Mode", &mut profile.mode, &AimMode::ALL, AimMode::label);

    if profile.mode == AimMode::Legit {
        ui.checkbox("Auto Fire", &mut profile.auto_fire);
        ui.checkbox("Silent Aim", &mut profile.silent_aim);
    }
    if profile.is_auto_fire() {
        ui.slider_config("Fire Delay", AUTO_FIRE_DELAY_MIN, AUTO_FIRE_DELAY_MAX)
            .display_format("%.0f ms")
            .build(&mut profile.auto_fire_delay_ms);
    }
    if !profile.is_rage() {
        ui.checkbox("Visible Only", &mut profile.vis_check);
    }
    ui.checkbox("Prediction", &mut profile.prediction);

    ui.slider_config("FOV", AIM_FOV_MIN, AIM_FOV_MAX)
        .display_format("%.0f deg")
        .build(&mut profile.fov);

    if profile.is_rage() {
        ui.checkbox("Auto-Wall", &mut profile.auto_wall);
        ui.slider_config("Min Damage", RAGE_MIN_DAMAGE_MIN, RAGE_MIN_DAMAGE_MAX)
            .display_format("%.0f HP")
            .build(&mut profile.min_damage);
    }

    if !profile.is_silent() {
        ui.slider_config("Smoothing", AIM_SPEED_MIN, AIM_SPEED_MAX)
            .display_format("%.0f")
            .build(&mut profile.speed);
    }

    let hitbox_preview = profile.hitboxes.summary();
    if let Some(_combo) = ui.begin_combo("Hitboxes", &hitbox_preview) {
        for kind in HitboxKind::ALL {
            ui.checkbox(kind.label(), profile.hitboxes.flag_mut(kind));
        }
    }

    if !profile.is_auto_fire() {
        enum_combo(ui, "Aim Key", &mut profile.key, &AimKey::ALL, AimKey::label);
    }
}

fn render_anti_aim_tab(ui: &Ui, cfg: &mut Config) {
    ui.spacing();
    ui.checkbox("Enable Anti-Aim", &mut cfg.anti_aim.enabled);
    if !cfg.anti_aim.enabled {
        return;
    }
    ui.text_disabled(if crate::game::anti_aim::network_available() {
        "Network hook active"
    } else {
        "Network hook unavailable"
    });
    ui.separator();

    enum_combo(
        ui,
        "Pitch",
        &mut cfg.anti_aim.pitch,
        &AntiAimPitch::ALL,
        AntiAimPitch::label,
    );
    enum_combo(
        ui,
        "Yaw",
        &mut cfg.anti_aim.yaw,
        &AntiAimYaw::ALL,
        AntiAimYaw::label,
    );

    if cfg.anti_aim.yaw == AntiAimYaw::Spin {
        ui.slider_config("Spin Speed", SPIN_SPEED_MIN, SPIN_SPEED_MAX)
            .display_format("%.0f deg/s")
            .build(&mut cfg.anti_aim.spin_speed);
    }
}

fn render_weapon_tab(ui: &Ui, cfg: &mut Config) {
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
    ui.text("Hit Debuffs");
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

fn render_player_tab(ui: &Ui, cfg: &mut Config) {
    ui.spacing();
    ui.checkbox("Air Strafe", &mut cfg.player.air_strafe);
    if cfg.player.air_strafe {
        ui.slider_config("Air Speed", AIR_SPEED_MIN, AIR_SPEED_MAX)
            .display_format("%.1f")
            .build(&mut cfg.player.air_speed);
    }
    ui.checkbox("Double Jump", &mut cfg.player.double_jump);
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

fn render_visuals_tab(ui: &Ui, cfg: &mut Config) {
    ui.spacing();
    ui.checkbox("FOV Changer", &mut cfg.visuals.fov_enabled);
    if cfg.visuals.fov_enabled {
        ui.slider_config("FOV", FOV_MIN, FOV_MAX)
            .display_format("%.0f")
            .build(&mut cfg.visuals.fov);
    }

    ui.checkbox("Third Person", &mut cfg.visuals.third_person);
    if cfg.visuals.third_person {
        ui.slider_config("Camera Distance", THIRD_PERSON_MIN, THIRD_PERSON_MAX)
            .display_format("%.1fm")
            .build(&mut cfg.visuals.third_person_dist);
    }
}

fn render_esp_tab(ui: &Ui, cfg: &mut Config) {
    ui.spacing();
    esp_group_row(ui, "Enemies", &mut cfg.esp.enemies);
    esp_group_row(ui, "Teammates", &mut cfg.esp.teammates);

    if !cfg.esp.enemies.enabled && !cfg.esp.teammates.enabled {
        return;
    }
    ui.separator();
    ui.checkbox("Boxes", &mut cfg.esp.boxes);
    ui.checkbox("Tracers", &mut cfg.esp.tracers);
    ui.checkbox("Names", &mut cfg.esp.show_name);
    ui.checkbox("Health Bar", &mut cfg.esp.show_health);
    ui.checkbox("Distance", &mut cfg.esp.show_distance);

    ui.separator();
    ui.slider_config("Max Distance", ESP_DIST_MIN, ESP_DIST_MAX)
        .display_format("%.0fm")
        .build(&mut cfg.esp.max_distance);
}

fn render_misc_tab(ui: &Ui, cfg: &mut Config) -> bool {
    ui.spacing();
    ui.checkbox("Watermark", &mut cfg.misc.watermark);
    ui.separator();
    if ui.button("Save Settings") {
        config::save(cfg);
    }
    ui.same_line();
    if ui.button("Load Settings") {
        config::reload_into(cfg);
    }
    ui.spacing();
    ui.button("Unload")
}

fn enum_combo<T: Copy + PartialEq>(
    ui: &Ui,
    label: &str,
    current: &mut T,
    options: &[T],
    name: fn(T) -> &'static str,
) {
    if let Some(_combo) = ui.begin_combo(label, name(*current)) {
        for &opt in options {
            if ui
                .selectable_config(name(opt))
                .selected(*current == opt)
                .build()
            {
                *current = opt;
            }
        }
    }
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
