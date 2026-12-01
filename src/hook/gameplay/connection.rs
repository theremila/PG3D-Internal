//! Observe failures rather than inferring them from a shared matchmaking panel.
use super::*;

pub(super) unsafe extern "C" fn detour_disconnected(this: Object, method: *const c_void) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };
    h.failed_connection.store(this as usize, Ordering::Release);
    if let Some(original) = h.disconnected_orig {
        unsafe { original(this, method) };
    }
}

pub(super) unsafe extern "C" fn detour_joined(this: Object, method: *const c_void) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };
    h.failed_connection.store(0, Ordering::Release);
    if let Some(original) = h.joined_orig {
        unsafe { original(this, method) };
    }
}

macro_rules! failure_hook {
    ($name:ident, $field:ident, $argument:ty) => {
        pub(super) unsafe extern "C" fn $name(
            this: Object,
            reason: $argument,
            method: *const c_void,
        ) {
            let _guard = CallGuard::enter();
            let Some(h) = HOOKS.get() else {
                return;
            };
            h.failed_connection.store(this as usize, Ordering::Release);
            if let Some(original) = h.$field {
                unsafe { original(this, reason, method) };
            }
        }
    };
}
failure_hook!(detour_connect_failed, connect_failed_orig, i32);
failure_hook!(detour_connection_failed, connection_failed_orig, i32);
failure_hook!(detour_join_failed, join_failed_orig, bool);
