use super::*;
use crate::core::scope::without_penalty;

pub(super) unsafe extern "C" fn detour_sensitivity(this: Object, method: *const c_void) -> f32 {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return 0.0;
    };
    let Some(original) = h.scope_sensitivity_orig else {
        return 0.0;
    };
    let value = unsafe { original(this, method) };
    if INSTALLED.load(Ordering::Acquire)
        && config::global().read().misc.no_scope_sensitivity_reduction
        && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk())
        && let Some(scope) = sdk.scope.as_ref()
        && let Some(player) = scope.camera_player(this)
        && sdk.player.is_local(player)
        && let Some(factor) = scope.sensitivity_factor(api, this)
    {
        return without_penalty(value, factor);
    }
    value
}
