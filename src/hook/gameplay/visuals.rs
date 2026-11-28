use super::*;

pub(super) unsafe extern "C" fn detour_set_fov(
    cam: Object,
    mut value: f32,
    method_info: *const c_void,
) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };

    if INSTALLED.load(Ordering::Acquire) {
        let (enabled, target_fov) = {
            let cfg = config::global().read();
            (cfg.visuals.fov_enabled, cfg.visuals.fov)
        };
        if enabled
            && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk())
            && sdk.camera.main_camera(api) == Some(cam)
        {
            value = target_fov;
        }
    }

    unsafe { (h.set_fov_orig)(cam, value, method_info) };
}

pub(super) unsafe extern "C" fn detour_skin_late(this: Object, method_info: *const c_void) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else { return };
    if let Some(original) = h.skin_late_orig {
        unsafe { original(this, method_info) };
    }
    if INSTALLED.load(Ordering::Acquire)
        && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk())
        && let Some(player) = sdk.player.local_skin_player(this)
    {
        if let Some(frame) = sdk.unity.frame_count(api) {
            h.local_player.store(player as usize, Ordering::Relaxed);
            h.local_player_frame.store(frame, Ordering::Relaxed);
        }
        let cfg = config::global().read().visuals.clone();
        let angles = *h.aa_angles.read();
        h.third_person_state
            .lock()
            .update(api, sdk, player, &cfg, angles, false);
    }
}

pub(super) unsafe extern "C" fn detour_pre_cull(camera: Object, method_info: *const c_void) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else { return };
    if let Some(original) = h.pre_cull_orig {
        unsafe { original(camera, method_info) };
    }
    if INSTALLED.load(Ordering::Acquire)
        && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk())
        && sdk.camera.main_camera(api) == Some(camera)
        && let Some(frame) = sdk.unity.frame_count(api)
        && h.local_player_frame.load(Ordering::Relaxed) == frame
    {
        // Only use a player reference observed during this same Unity frame.
        let player = h.local_player.load(Ordering::Relaxed) as Object;
        if player.is_null() {
            return;
        }
        let cfg = config::global().read().visuals.clone();
        let angles = *h.aa_angles.read();
        h.third_person_state
            .lock()
            .update(api, sdk, player, &cfg, angles, false);
    }
}

pub(super) unsafe extern "C" fn detour_animation_late(this: Object, method_info: *const c_void) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else { return };
    if INSTALLED.load(Ordering::Acquire)
        && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk())
    {
        let player = h.local_player.load(Ordering::Relaxed) as Object;
        if !player.is_null() && sdk.player.is_player_animation(this, player) {
            h.third_person_state.lock().restore_pose(api, sdk, player);
        }
    }
    if let Some(original) = h.animation_late_orig {
        unsafe { original(this, method_info) };
    }
    if INSTALLED.load(Ordering::Acquire)
        && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk())
        && let Some(frame) = sdk.unity.frame_count(api)
        && h.local_player_frame.load(Ordering::Relaxed) == frame
    {
        let player = h.local_player.load(Ordering::Relaxed) as Object;
        if player.is_null() || !sdk.player.is_player_animation(this, player) {
            return;
        }
        h.animation_updates.fetch_add(1, Ordering::Relaxed);
        let cfg = config::global().read().visuals.clone();
        let angles = *h.aa_angles.read();
        h.third_person_state
            .lock()
            .update(api, sdk, player, &cfg, angles, true);
    }
}
