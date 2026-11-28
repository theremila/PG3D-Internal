use super::WeaponSdk;
use crate::core::config::{PlayerConfig, WeaponConfig};
use crate::il2cpp::Object;
use crate::memory;

fn write<T>(base: usize, offset: Option<usize>, val: T) {
    if let Some(off) = offset {
        unsafe { memory::write(base + off, val) };
    }
}

impl WeaponSdk {
    pub fn set_double_jump(&self, weapon: Object, enabled: bool) {
        write(weapon as usize, self.is_double_jump, enabled);
    }

    /// Applies enabled weapon and player-attribute modifiers to a live weapon.
    pub fn apply_mods(&self, weapon: Object, weapon_cfg: &WeaponConfig, player_cfg: &PlayerConfig) {
        if weapon.is_null() {
            return;
        }
        let base = weapon as usize;

        if weapon_cfg.no_spread {
            write(base, self.first_shot_scatter, false);
            write(base, self.first_shot_scatter_zoom, false);
            write(base, self.enable_rocket_scatter, false);
            write(base, self.move_scatter_coeff, 0.0_f32);
            write(base, self.move_scatter_coeff_zoom, 0.0_f32);
            write(base, self.tek_koof, 0.0_f32);
            write(base, self.up_koof_fire, 0.0_f32);
            write(base, self.up_koof_fire_zoom, 0.0_f32);
            write(base, self.max_koof_zoom, 0.0_f32);
        }
        if weapon_cfg.no_recoil {
            write(base, self.recoil_coeff_zoom, 0.0_f32);
        }
        if weapon_cfg.xray_scopes {
            write(base, self.zoom_xray, true);
        }
        if weapon_cfg.better_scope {
            write(base, self.consider_scope_values, true);
            write(base, self.scope_circle_radius, 9999.0_f32);
            write(base, self.scope_points_speed, 0.0_f32);
            write(base, self.scope_movement_speed, 0.0_f32);
        }
        if weapon_cfg.instant_charge {
            write(base, self.charge_time, 0.0_f32);
            write(base, self.slowdown_charge_time, 0.0_f32);
        }
        if weapon_cfg.infinite_ammo {
            write(base, self.is_unlimited_ammo, true);
        }
        if weapon_cfg.criticals {
            write(base, self.first_kill_critical, true);
            write(base, self.critical_after_reload, true);
        }
        if weapon_cfg.anti_barrier {
            write(base, self.ignore_barrier, true);
            write(base, self.ignore_sly_wolf, true);
            write(base, self.ignore_reflector, true);
        }
        if weapon_cfg.debuffs.poison {
            write(base, self.is_poisoning, true);
            write(base, self.poison_count, 10_i32);
            write(base, self.poison_damage_mult, 2.0_f32);
            write(base, self.poison_time, 10.0_f32);
        }
        if weapon_cfg.debuffs.slowdown {
            write(base, self.is_slowdown, true);
            write(base, self.slowdown_coeff, 0.2_f32);
            write(base, self.slowdown_time, 10.0_f32);
            write(base, self.is_slowdown_stack, true);
        }
        if weapon_cfg.debuffs.charm {
            write(base, self.is_charm, true);
        }
        if weapon_cfg.debuffs.curse {
            write(base, self.is_cursing, true);
            write(base, self.curse_time, 10.0_f32);
            write(base, self.curse_damage_mult, 2.0_f32);
        }
        if weapon_cfg.debuffs.stun {
            write(base, self.is_stun, true);
            write(base, self.stun_coeff, 0.2_f32);
            write(base, self.stun_time, 5.0_f32);
            write(base, self.stun_radius, 15.0_f32);
        }
        if weapon_cfg.debuffs.lightning {
            write(base, self.is_lightning, true);
        }

        if player_cfg.double_jump {
            write(base, self.is_double_jump, true);
        }
        if player_cfg.speed_boost {
            write(base, self.speed_modifier, player_cfg.speed_mult);
        }
        if player_cfg.anti_headshot {
            write(base, self.is_reduced_hs_damage, true);
            write(base, self.reduced_hs_damage_mult, 0.0_f32);
        }
        if player_cfg.immunities {
            write(base, self.fire_immunity, true);
            write(base, self.bleeding_immunity, true);
            write(base, self.toxic_immunity, true);
            write(base, self.is_stun_resist, true);
        }
    }
}
