use super::*;
use crate::sdk::weapon::wallbang_projectile::{FnRocketWallbangCallback, RocketWallbangScope};

/// Also place this guard around the original calls in existing Rocket Update
/// and FixedUpdate detours. It must not outlive a synchronous native call.
pub(super) fn begin(h: &HookState, rocket: Object) -> Option<RocketWallbangScope<'_>> {
    if !INSTALLED.load(Ordering::Acquire)
        || h.action_cleanup_requested.load(Ordering::Acquire)
        || is_menu_open()
        || !config::global().read().weapon.wallbang
    {
        return None;
    }
    let (api, sdk) = h.runtime.api().zip(h.runtime.sdk())?;
    let bindings = sdk.weapon.rocket_wallbang.as_ref()?;
    let owner = bindings.owner(rocket)?;
    if !sdk.player.is_local_with(api, owner) {
        return None;
    }
    bindings.begin(api, rocket, owner)
}

unsafe fn callback(index: usize, rocket: Object, other: Object, method_info: *const c_void) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else { return };
    let Some(original) = h.rocket_wallbang_callback_originals[index] else {
        return;
    };
    let _scope = begin(h, rocket);
    unsafe { original(rocket, other, method_info) };
}

unsafe extern "C" fn collision(rocket: Object, other: Object, method_info: *const c_void) {
    unsafe { callback(0, rocket, other, method_info) };
}
unsafe extern "C" fn enter(rocket: Object, other: Object, method_info: *const c_void) {
    unsafe { callback(1, rocket, other, method_info) };
}
unsafe extern "C" fn stay(rocket: Object, other: Object, method_info: *const c_void) {
    unsafe { callback(2, rocket, other, method_info) };
}
unsafe extern "C" fn exit(rocket: Object, other: Object, method_info: *const c_void) {
    unsafe { callback(3, rocket, other, method_info) };
}

pub(super) const DETOURS: [FnRocketWallbangCallback; 4] = [collision, enter, stay, exit];
