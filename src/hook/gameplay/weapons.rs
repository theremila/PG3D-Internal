use super::*;

pub(super) unsafe extern "C" fn detour_weapon_update(this: Object, method_info: *const c_void) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };

    if INSTALLED.load(Ordering::Acquire)
        && let Some(sdk) = h.runtime.sdk()
    {
        if this as usize == h.local_weapon.load(Ordering::Relaxed) {
            let rocket_num = sdk.weapon.rocket_num(this);
            let is_bazooka = sdk.weapon.is_bazooka(this);
            h.registry.lock().observe_weapon(rocket_num, is_bazooka);
        }

        let cfg = config::global().read().clone();
        if cfg.weapon.any_active() {
            sdk.weapon.apply_mods(this, &cfg.weapon);
        }
        if cfg.visuals.auto_strafe
            && cfg.weapon.double_jump
            && this as usize == h.local_weapon.load(Ordering::Relaxed)
            && let Some(api) = h.runtime.api()
            && let Some(frame) = sdk.unity.frame_count(api)
        {
            use hudhook::windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
            let held = unsafe { GetAsyncKeyState(0x20) as u16 & 0x8000 != 0 };
            let allowed = h.jump_gate.lock().allow_double_jump(frame, held);
            sdk.weapon.set_double_jump(this, allowed);
        }
    }

    let saved_cam = if INSTALLED.load(Ordering::Acquire) {
        begin_silent_cam(h)
    } else {
        None
    };

    if let Some(orig) = h.weapon_update_orig {
        unsafe { orig(this, method_info) };
    }

    end_silent_cam(h, saved_cam);
}

pub(super) unsafe extern "C" fn detour_rocket_update(this: Object, method_info: *const c_void) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };

    if INSTALLED.load(Ordering::Acquire)
        && let Some(sdk) = h.runtime.sdk()
        && let Some((speed, gravity)) = sdk.weapon.rocket_ballistics(this)
        && let Some(num) = sdk.weapon.rocket_weapon_num(this)
    {
        h.registry
            .lock()
            .record_rocket_ballistics(num, speed, gravity);
    }

    if let Some(orig) = h.rocket_update_orig {
        unsafe { orig(this, method_info) };
    }
}
