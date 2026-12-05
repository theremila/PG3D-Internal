#![allow(dead_code)]
use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

mod il2cpp {
    use super::*;
    pub type Object = *mut c_void;
    pub type Image = usize;
    pub type Method = *const c_void;
    #[derive(Default)]
    pub struct Il2CppApi {
        pub missing: bool,
    }
    impl Il2CppApi {
        pub fn class_from_name(&self, _: Image, namespace: &str, name: &str) -> Option<usize> {
            assert_eq!((namespace, name), ("", "Player_move_c"));
            (!self.missing).then_some(1)
        }
        pub fn method_with_signature(
            &self,
            class: usize,
            name: &str,
            args: &[&str],
        ) -> Option<Method> {
            assert_eq!(class, 1);
            assert_eq!(name, "IsTargetBehindThickWall");
            assert_eq!(args, ["UnityEngine.Transform", "System.Single"]);
            Some(std::ptr::dangling())
        }
        pub fn method_pointer(&self, _: Method) -> Option<*mut c_void> {
            Some(original as *const () as *mut c_void)
        }
    }
}
mod memory {
    use super::*;
    pub fn get_module_handle(_: &str) -> Option<usize> {
        Some(1)
    }
    pub fn get_proc_address(_: usize, name: &str) -> Option<*mut c_void> {
        Some(match name {
            "il2cpp_method_get_return_type" => return_type as *const () as *mut c_void,
            "il2cpp_type_get_type" => type_kind as *const () as *mut c_void,
            "il2cpp_method_get_flags" => flags as *const () as *mut c_void,
            _ => return None,
        })
    }
    unsafe extern "C" fn return_type(_: *const c_void) -> *const c_void {
        std::ptr::dangling()
    }
    unsafe extern "C" fn type_kind(_: *const c_void) -> i32 {
        RETURN_KIND.load(Ordering::Relaxed) as i32
    }
    unsafe extern "C" fn flags(_: *const c_void, _: *mut u32) -> u32 {
        FLAGS.load(Ordering::Relaxed)
    }
}
#[path = "../../src/sdk/weapon/wallbang_obstruction.rs"]
mod binding;
mod sdk {
    pub mod weapon {
        pub mod wallbang_obstruction {
            pub use crate::binding::FnWallbangObstruction;
        }
    }
}
use il2cpp::Object;
static RETURN_KIND: AtomicU32 = AtomicU32::new(2);
static FLAGS: AtomicU32 = AtomicU32::new(0);
static INSTALLED: AtomicBool = AtomicBool::new(true);
static MENU: AtomicBool = AtomicBool::new(false);
static ENABLED: AtomicBool = AtomicBool::new(true);
static LOCAL: AtomicUsize = AtomicUsize::new(1);
static CALLS: AtomicUsize = AtomicUsize::new(0);
static ACTIVE: AtomicUsize = AtomicUsize::new(0);
static HOOKS: OnceLock<HookState> = OnceLock::new();
struct HookState {
    wallbang_obstruction_original: Option<binding::FnWallbangObstruction>,
    runtime: Runtime,
    action_cleanup_requested: AtomicBool,
}
struct Runtime;
struct Sdk {
    player: Player,
}
struct Player;
impl Runtime {
    fn api(&self) -> Option<&'static il2cpp::Il2CppApi> {
        Some(&API)
    }
    fn sdk(&self) -> Option<&'static Sdk> {
        Some(&SDK)
    }
}
static API: il2cpp::Il2CppApi = il2cpp::Il2CppApi { missing: false };
static SDK: Sdk = Sdk { player: Player };
impl Player {
    fn is_local_with(&self, _: &il2cpp::Il2CppApi, player: Object) -> bool {
        player as usize == LOCAL.load(Ordering::Relaxed)
    }
}
struct CallGuard;
impl CallGuard {
    fn enter() -> Self {
        ACTIVE.fetch_add(1, Ordering::Relaxed);
        Self
    }
}
impl Drop for CallGuard {
    fn drop(&mut self) {
        ACTIVE.fetch_sub(1, Ordering::Relaxed);
    }
}
fn is_menu_open() -> bool {
    MENU.load(Ordering::Relaxed)
}
mod config {
    use super::*;
    pub struct Config {
        pub weapon: Weapon,
    }
    pub struct Weapon {
        pub wallbang: bool,
    }
    pub struct Global;
    pub fn global() -> Global {
        Global
    }
    impl Global {
        pub fn read(&self) -> Config {
            Config {
                weapon: Weapon {
                    wallbang: ENABLED.load(Ordering::Relaxed),
                },
            }
        }
    }
}
#[path = "../../src/hook/gameplay/wallbang_obstruction.rs"]
mod hook;
unsafe extern "C" fn original(
    player: Object,
    target: Object,
    thickness: f32,
    method: *const c_void,
) -> bool {
    assert_eq!(target as usize, 23);
    assert_eq!(thickness.to_bits(), (-2.5_f32).to_bits());
    assert_eq!(method as usize, 47);
    CALLS.fetch_add(1, Ordering::Relaxed);
    player as usize != 3
}

#[test]
fn exact_binding_and_local_only_delegation() {
    assert!(binding::WallbangObstructionBindings::resolve(&API, 1).is_some());
    RETURN_KIND.store(12, Ordering::Relaxed);
    assert!(binding::WallbangObstructionBindings::resolve(&API, 1).is_none());
    RETURN_KIND.store(2, Ordering::Relaxed);
    FLAGS.store(0x10, Ordering::Relaxed);
    assert!(binding::WallbangObstructionBindings::resolve(&API, 1).is_none());
    FLAGS.store(0, Ordering::Relaxed);
    assert!(
        binding::WallbangObstructionBindings::resolve(&il2cpp::Il2CppApi { missing: true }, 1)
            .is_none()
    );
    let h = HOOKS.get_or_init(|| HookState {
        wallbang_obstruction_original: Some(original),
        runtime: Runtime,
        action_cleanup_requested: AtomicBool::new(false),
    });
    let call = |receiver: usize| unsafe {
        hook::query(receiver as Object, 23 as Object, -2.5, 47 as *const c_void)
    };
    assert!(!call(1));
    assert_eq!(CALLS.load(Ordering::Relaxed), 0);
    assert!(call(2));
    assert!(!call(3)); // Preserve both native boolean results.
    assert!(call(0)); // Never treat a null receiver as local.
    ENABLED.store(false, Ordering::Relaxed);
    assert!(call(1));
    ENABLED.store(true, Ordering::Relaxed);
    INSTALLED.store(false, Ordering::Relaxed);
    assert!(call(1));
    INSTALLED.store(true, Ordering::Relaxed);
    MENU.store(true, Ordering::Relaxed);
    assert!(call(1));
    MENU.store(false, Ordering::Relaxed);
    h.action_cleanup_requested.store(true, Ordering::Relaxed);
    assert!(call(1));
    h.action_cleanup_requested.store(false, Ordering::Relaxed);
    LOCAL.store(2, Ordering::Relaxed); // Local identity changes without rebinding.
    assert!(call(1));
    assert!(!call(2));
    assert_eq!(CALLS.load(Ordering::Relaxed), 8);
    assert_eq!(ACTIVE.load(Ordering::Relaxed), 0);
}
