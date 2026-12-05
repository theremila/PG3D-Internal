use crate::il2cpp::{Il2CppApi, Image, Object};
use crate::memory;
use std::ffi::c_void;

/// Player_move_c.IsTargetBehindThickWall(Transform, Single) -> Boolean.
pub type FnWallbangObstruction = unsafe extern "C" fn(Object, Object, f32, *const c_void) -> bool;

pub struct WallbangObstructionBindings {
    pub query_ptr: *mut c_void,
}

impl WallbangObstructionBindings {
    pub(super) fn resolve(api: &Il2CppApi, image: Image) -> Option<Self> {
        let player = api.class_from_name(image, "", "Player_move_c")?;
        let method = api.method_with_signature(
            player,
            "IsTargetBehindThickWall",
            &["UnityEngine.Transform", "System.Single"],
        )?;
        // Parameter matching alone does not establish the detour's return or
        // receiver ABI. Missing exports or a changed declaration disable it.
        let module = memory::get_module_handle("GameAssembly.dll")?;
        let return_type: unsafe extern "C" fn(*const c_void) -> *const c_void = unsafe {
            std::mem::transmute(memory::get_proc_address(
                module,
                "il2cpp_method_get_return_type",
            )?)
        };
        let type_kind: unsafe extern "C" fn(*const c_void) -> i32 = unsafe {
            std::mem::transmute(memory::get_proc_address(module, "il2cpp_type_get_type")?)
        };
        let flags: unsafe extern "C" fn(*const c_void, *mut u32) -> u32 = unsafe {
            std::mem::transmute(memory::get_proc_address(module, "il2cpp_method_get_flags")?)
        };
        let ty = unsafe { return_type(method.cast()) };
        let mut implementation_flags = 0;
        if ty.is_null()
            || unsafe { type_kind(ty) } != 0x02 // IL2CPP_TYPE_BOOLEAN
            || unsafe { flags(method.cast(), &mut implementation_flags) } & 0x10 != 0
        {
            return None;
        }
        let query_ptr = api.method_pointer(method)?;
        (!query_ptr.is_null()).then_some(Self { query_ptr })
    }
}
