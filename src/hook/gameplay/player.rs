use super::*;

pub(super) unsafe extern "C" fn detour_player_update(this: Object, method_info: *const c_void) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };

    let active = INSTALLED.load(Ordering::Acquire);
    let is_local = active && h.runtime.sdk().is_some_and(|sdk| sdk.player.is_local(this));

    if is_local && let Some(sdk) = h.runtime.sdk() {
        if let Some(api) = h.runtime.api()
            && let Some(frame) = sdk.unity.frame_count(api)
        {
            h.local_player.store(this as usize, Ordering::Relaxed);
            h.local_player_frame.store(frame, Ordering::Relaxed);
        }
        h.local_weapon.store(
            sdk.player.current_weapon(this).unwrap_or(ptr::null_mut()) as usize,
            Ordering::Relaxed,
        );
        let character = sdk.player.character(this).unwrap_or(ptr::null_mut()) as usize;
        if h.local_character.swap(character, Ordering::Relaxed) != character {
            h.air_strafer.lock().reset();
            *h.jump_gate.lock() = crate::features::air_strafer::JumpGate::default();
        }
    }

    let saved_cam_rot = if is_local { begin_silent_cam(h) } else { None };

    if is_local && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk()) {
        let weapon = sdk.player.current_weapon(this).unwrap_or(ptr::null_mut());
        let active = auto_fire_active() && !weapon.is_null() && !sdk.player.is_dead(api, this);
        let fire_interval = sdk.weapon.auto_fire_interval(api, weapon);
        let action = h.auto_fire.lock().next_action(
            this as usize,
            weapon as usize,
            active,
            if weapon.is_null() {
                None
            } else {
                sdk.weapon.auto_fire_charge_time(weapon)
            },
            Instant::now(),
        );
        let dispatched = action.map(|pressed| sdk.player.fire_action(api, this, pressed));
        if dispatched == Some(false) {
            h.auto_fire.lock().reset();
        }
        crate::core::diagnostics::record(0, || {
            format!(
                "fire active={active} target={} weapon={} action={action:?} invoke={dispatched:?} interval={fire_interval:.3} animation_hook={} animation_updates={}",
                auto_fire_active(),
                !weapon.is_null(),
                h.animation_late_orig.is_some(),
                h.animation_updates.load(Ordering::Relaxed)
            )
        });
    }
    unsafe { (h.player_update_orig)(this, method_info) };

    end_silent_cam(h, saved_cam_rot);

    if !active {
        return;
    }

    if is_local && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk()) {
        let cfg = config::global().read().clone();

        // Share the same angles with the late local-model pass.
        let mut aa_angles = None;
        if cfg.anti_aim.enabled {
            let flip = h.jitter_flip.fetch_xor(true, Ordering::Relaxed);
            let pitch = match cfg.anti_aim.pitch {
                AntiAimPitch::Off => 0.0,
                AntiAimPitch::Down => 89.0,
                AntiAimPitch::Up => -89.0,
                AntiAimPitch::Jitter => {
                    if flip {
                        89.0
                    } else {
                        -89.0
                    }
                }
            };
            let yaw = match cfg.anti_aim.yaw {
                AntiAimYaw::Off => 0.0,
                AntiAimYaw::Spin => {
                    (h.started_at.elapsed().as_secs_f32() * cfg.anti_aim.spin_speed) % 360.0
                }
                AntiAimYaw::Backward => 180.0,
                AntiAimYaw::Jitter => {
                    if flip {
                        135.0
                    } else {
                        225.0
                    }
                }
            };
            aa_angles = Some((pitch, yaw));
            if let Some(rot_tr) = sdk.player.camera_rotation_broadcast(this) {
                sdk.unity.set_transform_local_rotation(
                    api,
                    rot_tr,
                    Quat::from_euler_deg(pitch, yaw),
                );
            }
        }

        *h.aa_angles.write() = aa_angles;

        if let Some(control) = sdk.player.control(this) {
            let target = commands::view_target();
            if !cfg.menu_open
                && cfg.aim.enabled
                && !cfg.aim.silent_aim
                && let Some((position, factor, updated)) = target
                && updated.elapsed() < Duration::from_millis(100)
                && let Some(cam) = sdk.camera.main_camera(api)
                && let Some(transform) = sdk.unity.component_transform(api, cam)
                && let (Some(origin), Some(current)) = (
                    sdk.unity.transform_position(api, transform),
                    sdk.unity.transform_rotation(api, transform),
                )
                && let Some(desired) = Quat::look_rotation(position.sub(origin))
            {
                sdk.player.set_view_rotation(
                    api,
                    control,
                    current,
                    current.interpolate(desired, factor),
                );
            }
        }
    }

    let now = Instant::now();
    {
        let mut reg = h.registry.lock();
        reg.observe(this, now);
    }

    {
        let mut last = h.last_snapshot.lock();
        if now.duration_since(*last) < Duration::from_millis(8) {
            return;
        }
        *last = now;
    }

    let cfg = config::global().read().clone();

    if cfg.visuals.fov_enabled
        && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk())
        && let Some(cam) = sdk.camera.main_camera(api)
    {
        unsafe { (h.set_fov_orig)(cam, cfg.visuals.fov, ptr::null()) };
    }

    let mut reg = h.registry.lock();
    let mut snap = snapshot_lock().write();
    reg.build_snapshot(&h.runtime, &cfg, now, &mut snap);
}
