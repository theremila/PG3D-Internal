use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

use hudhook::mh::{MH_DisableHook, MH_EnableHook};
use hudhook::windows::Win32::UI::WindowsAndMessaging::{ClipCursor, ShowCursor};

use super::install::try_hook;
use super::{CallGuard, HOOKS, INSTALLED};
use crate::il2cpp::{Il2CppApi, Method};
use crate::sdk::unity::InputHookTargets;
use crate::unity::Vec2;

const CURSOR_LOCK_NONE: i32 = 0;

// Lock-free mirror of `cfg.menu_open` so input detours never contend on `config::global()`.
static MENU_OPEN: AtomicBool = AtomicBool::new(false);

type FnCursorSetLock = unsafe extern "C" fn(i32, *const c_void);
type FnCursorSetVisible = unsafe extern "C" fn(bool, *const c_void);
type FnNativeNotifyUpdate = unsafe extern "C" fn(i32, *mut NativeInputEventBuffer, *const c_void);
type FnLegacyArg1Bool = unsafe extern "C" fn(usize, *const c_void) -> bool;
type FnLegacyArg1Float = unsafe extern "C" fn(usize, *const c_void) -> f32;
type FnLegacyScrollDelta = unsafe extern "C" fn(*mut Vec2, *const c_void);

#[repr(C)]
pub(super) struct NativeInputEventBuffer {
    event_buffer: *mut c_void,
    event_count: i32,
    size_in_bytes: i32,
    capacity_in_bytes: i32,
}

#[inline]
pub fn is_menu_open() -> bool {
    MENU_OPEN.load(Ordering::Acquire)
}

#[inline]
fn should_block_input() -> bool {
    INSTALLED.load(Ordering::Acquire) && MENU_OPEN.load(Ordering::Acquire)
}

/// Generates the `LegacyHooks` struct, installation logic, and blocking detours from one table.
macro_rules! define_legacy_hooks {
    ($( $field:ident : $ty:ty => $detour:ident -> $ret:ty = $blocked:expr ),* $(,)?) => {
        struct LegacyHooks {
            $( $field: Option<$ty>, )*
        }

        impl LegacyHooks {
            unsafe fn create(targets: InputHookTargets, addrs: &mut Vec<usize>) -> Self {
                Self {
                    $(
                        $field: unsafe {
                            install_unique::<$ty>(targets.$field, $detour as *const () as *mut c_void, addrs)
                        },
                    )*
                }
            }
        }

        $(
            unsafe extern "C" fn $detour(arg: usize, method_info: *const c_void) -> $ret {
                let _guard = CallGuard::enter();
                let Some(h) = HOOKS.get() else {
                    return $blocked;
                };
                if should_block_input() {
                    return $blocked;
                }
                h.input
                    .legacy
                    .$field
                    .map_or($blocked, |orig| unsafe { orig(arg, method_info) })
            }
        )*
    };
}

define_legacy_hooks! {
    legacy_get_mouse_button: FnLegacyArg1Bool => detour_legacy_get_mouse_button -> bool = false,
    legacy_get_mouse_button_down: FnLegacyArg1Bool => detour_legacy_get_mouse_button_down -> bool = false,
    legacy_get_mouse_button_up: FnLegacyArg1Bool => detour_legacy_get_mouse_button_up -> bool = false,
    legacy_get_key: FnLegacyArg1Bool => detour_legacy_get_key -> bool = false,
    legacy_get_key_up: FnLegacyArg1Bool => detour_legacy_get_key_up -> bool = false,
    legacy_get_key_int: FnLegacyArg1Bool => detour_legacy_get_key_int -> bool = false,
    legacy_get_key_down_int: FnLegacyArg1Bool => detour_legacy_get_key_down_int -> bool = false,
    legacy_get_key_up_int: FnLegacyArg1Bool => detour_legacy_get_key_up_int -> bool = false,
    legacy_get_axis: FnLegacyArg1Float => detour_legacy_get_axis -> f32 = 0.0,
    legacy_get_axis_raw: FnLegacyArg1Float => detour_legacy_get_axis_raw -> f32 = 0.0,
    legacy_get_button: FnLegacyArg1Bool => detour_legacy_get_button -> bool = false,
    legacy_get_button_down: FnLegacyArg1Bool => detour_legacy_get_button_down -> bool = false,
    legacy_get_key_down_string: FnLegacyArg1Bool => detour_legacy_get_key_down_string -> bool = false,
}

unsafe fn install_unique<T: Copy>(
    target: Option<*mut c_void>,
    detour: *mut c_void,
    addrs: &mut Vec<usize>,
) -> Option<T> {
    let candidate = target.filter(|&ptr| {
        let addr = ptr as usize;
        addr != 0 && !addrs.contains(&addr)
    });
    let (addr, orig) = unsafe { try_hook::<T>(candidate, detour) };
    if addr != 0 {
        addrs.push(addr);
    }
    orig
}

pub(super) struct InputHooks {
    addrs: Vec<usize>,
    cursor_get_lock_method: Option<Method>,
    cursor_set_lock_orig: Option<FnCursorSetLock>,
    cursor_get_visible_method: Option<Method>,
    cursor_set_visible_orig: Option<FnCursorSetVisible>,
    native_notify_update_orig: Option<FnNativeNotifyUpdate>,
    legacy_scroll_delta_orig: Option<FnLegacyScrollDelta>,
    legacy: LegacyHooks,
    was_menu_open: AtomicBool,
    has_saved_cursor: AtomicBool,
    saved_lock_state: AtomicI32,
    saved_visible: AtomicBool,
    added_show_cursor: AtomicI32,
}

// Resolved IL2CPP method handles are immutable and only invoked on Unity's main thread.
unsafe impl Send for InputHooks {}
unsafe impl Sync for InputHooks {}

impl InputHooks {
    pub(super) unsafe fn create(targets: InputHookTargets) -> Self {
        let mut addrs = Vec::with_capacity(20);
        unsafe {
            let cursor_set_lock_orig = install_unique::<FnCursorSetLock>(
                targets.cursor_set_lock_state,
                detour_cursor_set_lock as *const () as *mut c_void,
                &mut addrs,
            );
            let cursor_set_visible_orig = install_unique::<FnCursorSetVisible>(
                targets.cursor_set_visible,
                detour_cursor_set_visible as *const () as *mut c_void,
                &mut addrs,
            );
            let native_notify_update_orig = install_unique::<FnNativeNotifyUpdate>(
                targets.native_input_notify_update,
                detour_native_notify_update as *const () as *mut c_void,
                &mut addrs,
            );
            let legacy_scroll_delta_orig = install_unique::<FnLegacyScrollDelta>(
                targets.legacy_get_mouse_scroll_delta,
                detour_legacy_get_mouse_scroll_delta as *const () as *mut c_void,
                &mut addrs,
            );
            let legacy = LegacyHooks::create(targets, &mut addrs);

            Self {
                addrs,
                cursor_get_lock_method: targets.cursor_get_lock_state,
                cursor_set_lock_orig,
                cursor_get_visible_method: targets.cursor_get_visible,
                cursor_set_visible_orig,
                native_notify_update_orig,
                legacy_scroll_delta_orig,
                legacy,
                was_menu_open: AtomicBool::new(false),
                has_saved_cursor: AtomicBool::new(false),
                saved_lock_state: AtomicI32::new(CURSOR_LOCK_NONE),
                saved_visible: AtomicBool::new(true),
                added_show_cursor: AtomicI32::new(0),
            }
        }
    }

    pub(super) unsafe fn enable_all(&self) {
        for &addr in &self.addrs {
            let _ = unsafe { MH_EnableHook(addr as *mut c_void) }.ok();
        }
    }

    pub(super) unsafe fn disable_all(&self) {
        MENU_OPEN.store(false, Ordering::Release);
        let _ = unsafe { ClipCursor(None) };
        for &addr in &self.addrs {
            let _ = unsafe { MH_DisableHook(addr as *mut c_void) }.ok();
        }
    }

    pub(super) fn cursor_managed(&self) -> bool {
        self.cursor_set_lock_orig.is_some()
            && self.cursor_set_visible_orig.is_some()
            && self.was_menu_open.load(Ordering::Acquire)
    }

    /// Synchronizes Unity's Cursor lock/visibility and Win32 clip/cursor count
    /// on Unity's main thread whenever `MENU_OPEN` transitions.
    pub(super) fn sync_on_main_thread(&self, api: Option<&Il2CppApi>) {
        if !INSTALLED.load(Ordering::Acquire) {
            return;
        }
        let open = MENU_OPEN.load(Ordering::Acquire);
        let was_open = self.was_menu_open.swap(open, Ordering::AcqRel);

        if open && !was_open {
            self.unlock_cursor(api);
        } else if open {
            let _ = unsafe { ClipCursor(None) };
        } else if was_open {
            self.restore_cursor();
        }
    }

    fn unlock_cursor(&self, api: Option<&Il2CppApi>) {
        if let Some(api) = api {
            if let Some(method) = self.cursor_get_lock_method {
                let res = unsafe { api.invoke(method, ptr::null_mut(), &mut []) };
                if let Some(current) = unsafe { api.unbox::<i32>(res) } {
                    self.saved_lock_state.store(current, Ordering::Relaxed);
                }
            }
            if let Some(method) = self.cursor_get_visible_method {
                let res = unsafe { api.invoke(method, ptr::null_mut(), &mut []) };
                if let Some(current) = unsafe { api.unbox::<bool>(res) } {
                    self.saved_visible.store(current, Ordering::Relaxed);
                }
            }
        }
        self.has_saved_cursor.store(true, Ordering::Release);

        if let Some(set_lock) = self.cursor_set_lock_orig {
            unsafe { set_lock(CURSOR_LOCK_NONE, ptr::null()) };
        }
        if let Some(set_vis) = self.cursor_set_visible_orig {
            unsafe { set_vis(true, ptr::null()) };
        }
        let _ = unsafe { ClipCursor(None) };
        let mut added = 0;
        for _ in 0..8 {
            added += 1;
            if unsafe { ShowCursor(true) } >= 0 {
                break;
            }
        }
        self.added_show_cursor.fetch_add(added, Ordering::Relaxed);
    }

    fn restore_cursor(&self) {
        let added = self.added_show_cursor.swap(0, Ordering::AcqRel);
        for _ in 0..added {
            unsafe { ShowCursor(false) };
        }
        if !self.has_saved_cursor.swap(false, Ordering::AcqRel) {
            return;
        }
        if let Some(set_lock) = self.cursor_set_lock_orig {
            unsafe { set_lock(self.saved_lock_state.load(Ordering::Relaxed), ptr::null()) };
        }
        if let Some(set_vis) = self.cursor_set_visible_orig {
            unsafe { set_vis(self.saved_visible.load(Ordering::Relaxed), ptr::null()) };
        }
    }
}

/// Called from the DX11 render loop whenever `cfg.menu_open` is observed or toggled.
pub fn set_menu_open(open: bool) {
    let prev = MENU_OPEN.swap(open, Ordering::AcqRel);
    if open && !prev {
        let _ = unsafe { ClipCursor(None) };
    }
}

/// Returns true once Unity Cursor unlock is active so ImGui avoids drawing a duplicate cursor.
pub fn is_cursor_unlocked() -> bool {
    INSTALLED.load(Ordering::Acquire) && HOOKS.get().is_some_and(|h| h.input.cursor_managed())
}

unsafe extern "C" fn detour_cursor_set_lock(value: i32, method_info: *const c_void) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };
    h.input.saved_lock_state.store(value, Ordering::Relaxed);
    if let Some(orig) = h.input.cursor_set_lock_orig {
        let forwarded = if should_block_input() {
            CURSOR_LOCK_NONE
        } else {
            value
        };
        unsafe { orig(forwarded, method_info) };
    }
}

unsafe extern "C" fn detour_cursor_set_visible(value: bool, method_info: *const c_void) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };
    h.input.saved_visible.store(value, Ordering::Relaxed);
    if let Some(orig) = h.input.cursor_set_visible_orig {
        let forwarded = if should_block_input() { true } else { value };
        unsafe { orig(forwarded, method_info) };
    }
}

unsafe extern "C" fn detour_native_notify_update(
    update_type: i32,
    event_buffer: *mut NativeInputEventBuffer,
    method_info: *const c_void,
) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };
    if should_block_input() && !event_buffer.is_null() {
        unsafe {
            (*event_buffer).event_count = 0;
            (*event_buffer).size_in_bytes = 0;
        }
    }
    if let Some(orig) = h.input.native_notify_update_orig {
        unsafe { orig(update_type, event_buffer, method_info) };
    }
}

unsafe extern "C" fn detour_legacy_get_mouse_scroll_delta(
    ret: *mut Vec2,
    method_info: *const c_void,
) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };
    if should_block_input() {
        if !ret.is_null() {
            unsafe { *ret = Vec2 { x: 0.0, y: 0.0 } };
        }
        return;
    }
    if let Some(orig) = h.input.legacy_scroll_delta_orig {
        unsafe { orig(ret, method_info) };
    }
}
