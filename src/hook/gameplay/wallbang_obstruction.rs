use super::*;
pub(super) use crate::sdk::weapon::wallbang_obstruction::FnWallbangObstruction as FnWallObstruction;

/// Bypass only the local attack owner's thickness test. This does not alter
/// Unity queries, colliders, damage multipliers, or iterator lifetimes.
pub(super) unsafe extern "C" fn query(
    this: Object,
    target: Object,
    thickness: f32,
    method_info: *const c_void,
) -> bool {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return true;
    };
    let Some(original): Option<FnWallObstruction> = h.wallbang_obstruction_original else {
        // Installation must publish the trampoline before enabling this hook.
        // An unavailable original must not grant passage through an obstruction.
        return true;
    };
    if !this.is_null()
        && INSTALLED.load(Ordering::Acquire)
        && !h.action_cleanup_requested.load(Ordering::Acquire)
        && !is_menu_open()
        && config::global().read().weapon.wallbang
        && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk())
        && sdk.player.is_local_with(api, this)
    {
        return false;
    }
    unsafe { original(this, target, thickness, method_info) }
}
