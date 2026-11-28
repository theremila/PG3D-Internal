use super::WeaponSdk;
use crate::core::config::WeaponConfig;
use crate::il2cpp::Object;
use crate::memory;

impl WeaponSdk {
    pub fn set_double_jump(&self, weapon: Object, enabled: bool) {
        if let Some(offset) = self.is_double_jump {
            unsafe { memory::write(weapon as usize + offset, enabled) };
        }
    }

    /// Applies enabled weapon and player-attribute modifiers to a live weapon.
    pub fn apply_mods(&self, weapon: Object, cfg: &WeaponConfig) {
        if weapon.is_null() {
            return;
        }
        let base = weapon as usize;

        if cfg.no_spread {
            write_bool(base, self.first_shot_scatter, false);
            write_bool(base, self.first_shot_scatter_zoom, false);
            write_bool(base, self.enable_rocket_scatter, false);
            write_f32(base, self.move_scatter_coeff, 0.0);
            write_f32(base, self.move_scatter_coeff_zoom, 0.0);
            write_f32(base, self.tek_koof, 0.0);
            write_f32(base, self.up_koof_fire, 0.0);
            write_f32(base, self.up_koof_fire_zoom, 0.0);
            write_f32(base, self.max_koof_zoom, 0.0);
        }

        if cfg.no_recoil {
            write_f32(base, self.recoil_coeff_zoom, 0.0);
        }

        if cfg.xray_scopes {
            write_bool(base, self.zoom_xray, true);
        }

        if cfg.better_scope {
            write_bool(base, self.consider_scope_values, true);
            write_f32(base, self.scope_circle_radius, 9999.0);
            write_f32(base, self.scope_points_speed, 0.0);
            write_f32(base, self.scope_movement_speed, 0.0);
        }

        if cfg.instant_charge {
            write_f32(base, self.charge_time, 0.0);
            write_f32(base, self.slowdown_charge_time, 0.0);
        }

        if cfg.infinite_ammo {
            write_bool(base, self.is_unlimited_ammo, true);
        }

        if cfg.criticals {
            write_bool(base, self.first_kill_critical, true);
            write_bool(base, self.critical_after_reload, true);
        }

        if cfg.anti_barrier {
            write_bool(base, self.ignore_barrier, true);
            write_bool(base, self.ignore_sly_wolf, true);
            write_bool(base, self.ignore_reflector, true);
        }

        if cfg.debuffs.poison {
            write_bool(base, self.is_poisoning, true);
            write_i32(base, self.poison_count, 10);
            write_f32(base, self.poison_damage_mult, 2.0);
            write_f32(base, self.poison_time, 10.0);
        }

        if cfg.debuffs.slowdown {
            write_bool(base, self.is_slowdown, true);
            write_f32(base, self.slowdown_coeff, 0.2);
            write_f32(base, self.slowdown_time, 10.0);
            write_bool(base, self.is_slowdown_stack, true);
        }

        if cfg.debuffs.charm {
            write_bool(base, self.is_charm, true);
        }

        if cfg.debuffs.curse {
            write_bool(base, self.is_cursing, true);
            write_f32(base, self.curse_time, 10.0);
            write_f32(base, self.curse_damage_mult, 2.0);
        }

        if cfg.debuffs.stun {
            write_bool(base, self.is_stun, true);
            write_f32(base, self.stun_coeff, 0.2);
            write_f32(base, self.stun_time, 5.0);
            write_f32(base, self.stun_radius, 15.0);
        }

        if cfg.debuffs.lightning {
            write_bool(base, self.is_lightning, true);
        }

        if cfg.double_jump {
            write_bool(base, self.is_double_jump, true);
        }

        if cfg.speed_boost {
            write_f32(base, self.speed_modifier, cfg.speed_mult);
        }

        if cfg.anti_headshot {
            write_bool(base, self.is_reduced_hs_damage, true);
            write_f32(base, self.reduced_hs_damage_mult, 0.0);
        }

        if cfg.immunities {
            write_bool(base, self.fire_immunity, true);
            write_bool(base, self.bleeding_immunity, true);
            write_bool(base, self.toxic_immunity, true);
            write_bool(base, self.is_stun_resist, true);
        }
    }
}

fn write_bool(base: usize, offset: Option<usize>, val: bool) {
    if let Some(off) = offset {
        unsafe { memory::write::<u8>(base + off, u8::from(val)) };
    }
}

fn write_i32(base: usize, offset: Option<usize>, val: i32) {
    if let Some(off) = offset {
        unsafe { memory::write::<i32>(base + off, val) };
    }
}

fn write_f32(base: usize, offset: Option<usize>, val: f32) {
    if let Some(off) = offset {
        unsafe { memory::write::<f32>(base + off, val) };
    }
}
