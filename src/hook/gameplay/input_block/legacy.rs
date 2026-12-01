use super::*;

macro_rules! define_legacy_hooks {
    ($( $field:ident : $ty:ty => $detour:ident -> $ret:ty = $blocked:expr ),* $(,)?) => {
        pub(super) struct LegacyHooks {
            $( $field: Option<$ty>, )*
        }

        impl LegacyHooks {
            pub(super) unsafe fn create(targets: InputHookTargets, addrs: &mut Vec<usize>) -> Self {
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
