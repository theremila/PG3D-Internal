use super::*;
use crate::core::wallbang::AttackScope;

pub(super) type FnBallisticFixedUpdate = unsafe extern "C" fn(Object, *const c_void);
pub(super) type FnBallisticStartBullet = unsafe extern "C" fn(
    Object,
    Object,
    *const Vec3,
    *const Vec3,
    *const Vec3,
    bool,
    *const c_void,
    *const c_void,
);

fn enabled(h: &HookState, bullet: Object, incoming_context: Option<Object>) -> bool {
    if !INSTALLED.load(Ordering::Acquire)
        || h.action_cleanup_requested.load(Ordering::Acquire)
        || is_menu_open()
        || !config::global().read().weapon.wallbang
    {
        return false;
    }
    let Some((api, sdk)) = h.runtime.api().zip(h.runtime.sdk()) else {
        return false;
    };
    let Some(bindings) = sdk.weapon.wallbang_ballistic.as_ref() else {
        return false;
    };
    let owner = match incoming_context {
        Some(context) => bindings.start_owner(bullet, context),
        None => bindings.owner(bullet),
    };
    owner.is_some_and(|owner| sdk.player.is_local_with(api, owner))
}

pub(super) unsafe extern "C" fn fixed_update(bullet: Object, method: *const c_void) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else { return };
    let Some(original) = h.wallbang_ballistic_fixed_update_original else {
        return;
    };
    // Always enter, including false: a remote/nested callback must mask a local
    // outer attack scope. AttackScope must restore its previous state on Drop.
    let _scope = AttackScope::enter(enabled(h, bullet, None));
    unsafe { original(bullet, method) };
}

pub(super) unsafe extern "C" fn start_bullet(
    bullet: Object,
    context: Object,
    origin: *const Vec3,
    direction: *const Vec3,
    endpoint: *const Vec3,
    hit: bool,
    raycast_hit: *const c_void,
    method: *const c_void,
) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else { return };
    let Some(original) = h.wallbang_ballistic_start_bullet_original else {
        return;
    };
    let _scope = AttackScope::enter(enabled(h, bullet, Some(context)));
    unsafe {
        original(
            bullet,
            context,
            origin,
            direction,
            endpoint,
            hit,
            raycast_hit,
            method,
        )
    };
}
