use std::ffi::c_void;

use crate::il2cpp::{Il2CppApi, Image, Method};

pub struct WeaponSdk {
    pub update_ptr: Option<*mut c_void>,
    bazooka: Option<usize>,
    rocket_num: Option<usize>,

    pub rocket_update_ptr: Option<*mut c_void>,
    rocket_settings_off: Option<usize>,
    rocket_weapon_off: Option<usize>,
    rocket_start_force_off: Option<usize>,
    rocket_use_gravity_off: Option<usize>,

    // Spread & Recoil
    first_shot_scatter: Option<usize>,
    first_shot_scatter_zoom: Option<usize>,
    enable_rocket_scatter: Option<usize>,
    move_scatter_coeff: Option<usize>,
    move_scatter_coeff_zoom: Option<usize>,
    tek_koof: Option<usize>,
    up_koof_fire: Option<usize>,
    up_koof_fire_zoom: Option<usize>,
    max_koof_zoom: Option<usize>,
    recoil_coeff_zoom: Option<usize>,

    // Scope & Utility
    zoom_xray: Option<usize>,
    consider_scope_values: Option<usize>,
    scope_circle_radius: Option<usize>,
    scope_points_speed: Option<usize>,
    scope_movement_speed: Option<usize>,
    charge_time: Option<usize>,
    is_charging: Option<usize>,
    shot_interval: Option<Method>,
    all_renderers: Option<Method>,
    slowdown_charge_time: Option<usize>,
    is_unlimited_ammo: Option<usize>,

    // Combat
    first_kill_critical: Option<usize>,
    critical_after_reload: Option<usize>,
    ignore_barrier: Option<usize>,
    ignore_sly_wolf: Option<usize>,
    ignore_reflector: Option<usize>,

    // Debuffs on Hit
    is_poisoning: Option<usize>,
    poison_count: Option<usize>,
    poison_damage_mult: Option<usize>,
    poison_time: Option<usize>,
    is_slowdown: Option<usize>,
    slowdown_coeff: Option<usize>,
    slowdown_time: Option<usize>,
    is_slowdown_stack: Option<usize>,
    is_charm: Option<usize>,
    is_cursing: Option<usize>,
    curse_time: Option<usize>,
    curse_damage_mult: Option<usize>,
    is_stun: Option<usize>,
    stun_coeff: Option<usize>,
    stun_time: Option<usize>,
    stun_radius: Option<usize>,
    is_lightning: Option<usize>,

    // Movement & Defense
    is_double_jump: Option<usize>,
    speed_modifier: Option<usize>,
    is_reduced_hs_damage: Option<usize>,
    reduced_hs_damage_mult: Option<usize>,
    fire_immunity: Option<usize>,
    bleeding_immunity: Option<usize>,
    toxic_immunity: Option<usize>,
    is_stun_resist: Option<usize>,
}

unsafe impl Send for WeaponSdk {}
unsafe impl Sync for WeaponSdk {}

mod ballistics;
mod fire;
mod modifiers;
mod rendering;

impl WeaponSdk {
    pub fn resolve(api: &Il2CppApi, game_image: Image) -> Option<Self> {
        let cls = api.class_from_name(game_image, "", "WeaponSounds")?;
        let off = |name: &str| api.field_offset(cls, name);
        let update_ptr = api
            .method_from_name(cls, "Update", 0)
            .and_then(|m| api.method_pointer(m));

        let rocket_cls = api.class_from_name(game_image, "", "Rocket");
        let rocket_update_ptr = rocket_cls
            .and_then(|c| api.method_from_name(c, "Update", 0))
            .and_then(|m| api.method_pointer(m));
        let rocket_settings_off =
            rocket_cls.and_then(|c| api.field_offset_by_type(c, "RocketSettings"));

        let settings_cls = api.class_from_name(game_image, "", "RocketSettings");
        let rocket_start_force_off = settings_cls.and_then(|c| api.field_offset(c, "startForce"));
        let rocket_use_gravity_off = settings_cls.and_then(|c| api.field_offset(c, "useGravity"));

        Some(Self {
            update_ptr,
            bazooka: off("bazooka"),
            rocket_num: off("rocketNum"),
            rocket_update_ptr,
            rocket_settings_off,
            rocket_weapon_off: rocket_cls
                .and_then(|cls| api.field_offset_by_type(cls, "WeaponSounds")),
            rocket_start_force_off,
            rocket_use_gravity_off,
            first_shot_scatter: off("firstShotScatter"),
            first_shot_scatter_zoom: off("firstShotScatterZoom"),
            enable_rocket_scatter: off("enableRocketScatter"),
            move_scatter_coeff: off("moveScatterCoeff"),
            move_scatter_coeff_zoom: off("moveScatterCoeffZoom"),
            tek_koof: off("tekKoof"),
            up_koof_fire: off("upKoofFire"),
            up_koof_fire_zoom: off("upKoofFireZoom"),
            max_koof_zoom: off("maxKoofZoom"),
            recoil_coeff_zoom: off("recoilCoeffZoom"),
            zoom_xray: off("zoomXray"),
            consider_scope_values: off("considerScopeValues"),
            scope_circle_radius: off("scopeCircleRadius"),
            scope_points_speed: off("scopePointsSpeed"),
            scope_movement_speed: off("scopeMovementSpeed"),
            charge_time: off("chargeTime"),
            is_charging: off("isCharging"),
            all_renderers: api.method_from_name(cls, "业且下丈丕丕丈不业", 0),
            shot_interval: api.method_from_name(cls, "业丑七业丙且丞丕一", 0),
            slowdown_charge_time: off("SlowdownChargeTime"),
            is_unlimited_ammo: off("isUnlimitedAmmo"),
            first_kill_critical: off("firstKillCritical"),
            critical_after_reload: off("isCriticalHitAfterReload"),
            ignore_barrier: off("ignoreBarrier"),
            ignore_sly_wolf: off("ignoreSlyWolf"),
            ignore_reflector: off("ignoreReflector"),
            is_poisoning: off("isPoisoning"),
            poison_count: off("poisonCount"),
            poison_damage_mult: off("poisonDamageMultiplier"),
            poison_time: off("poisonTime"),
            is_slowdown: off("isSlowdown"),
            slowdown_coeff: off("slowdownCoeff"),
            slowdown_time: off("slowdownTime"),
            is_slowdown_stack: off("isSlowdownStack"),
            is_charm: off("isCharm"),
            is_cursing: off("isCursing"),
            curse_time: off("curseTime"),
            curse_damage_mult: off("curseDamageMultiplier"),
            is_stun: off("isStun"),
            stun_coeff: off("stunCoeff"),
            stun_time: off("stunTime"),
            stun_radius: off("stunRadius"),
            is_lightning: off("isLightning"),
            is_double_jump: off("isDoubleJump"),
            speed_modifier: off("speedModifier"),
            is_reduced_hs_damage: off("isReducedHeadshotDamage"),
            reduced_hs_damage_mult: off("reducedHeadshotDamageMultiplier"),
            fire_immunity: off("fireImmunity"),
            bleeding_immunity: off("bleedingImmunity"),
            toxic_immunity: off("toxicImmunity"),
            is_stun_resist: off("isStunResist"),
        })
    }
}
