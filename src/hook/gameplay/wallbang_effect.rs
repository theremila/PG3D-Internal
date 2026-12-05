use super::*;

pub(super) type FnEffectQuery = unsafe extern "C" fn(Object, i32, *const c_void) -> bool;

fn should_override(h: &HookState, receiver: Object, effect: i32) -> bool {
    if effect != crate::sdk::weapon::wallbang_effect::BREAK_OUT_ALL_WEAPONS
        || !INSTALLED.load(Ordering::Acquire)
        || h.action_cleanup_requested.load(Ordering::Acquire)
        || is_menu_open()
        || !config::global().read().weapon.wallbang
    {
        return false;
    }
    let Some((api, sdk)) = h.runtime.api().zip(h.runtime.sdk()) else {
        return false;
    };
    sdk.weapon
        .wallbang_effect
        .as_ref()
        .and_then(|bindings| bindings.owner(receiver))
        .is_some_and(|owner| sdk.player.is_local_with(api, owner))
}

/// Must be installed with a captured original before enabling the detour.
pub(super) unsafe extern "C" fn query(
    receiver: Object,
    effect: i32,
    method: *const c_void,
) -> bool {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return false;
    };
    let Some(original) = h.wallbang_effect_original else {
        return false;
    };
    if should_override(h, receiver, effect) {
        true
    } else {
        unsafe { original(receiver, effect, method) }
    }
}
