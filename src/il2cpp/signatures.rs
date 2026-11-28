use super::{Class, Il2CppApi, Il2CppType, Method};
use crate::memory;
use std::{
    ffi::{CStr, c_void},
    mem::transmute,
};

impl Il2CppApi {
    /// Bind only an overload whose runtime parameter types match the call ABI.
    /// In particular, generic GetComponentInParent(bool) is not the Type overload.
    pub fn method_with_signature(
        &self,
        class: Class,
        name: &str,
        parameters: &[&str],
    ) -> Option<Method> {
        let method = self.method_from_name(class, name, parameters.len() as i32)?;
        let module = memory::get_module_handle("GameAssembly.dll")?;
        let parameter: unsafe extern "C" fn(Method, u32) -> Il2CppType =
            unsafe { transmute(memory::get_proc_address(module, "il2cpp_method_get_param")?) };
        let free: unsafe extern "C" fn(*mut c_void) =
            unsafe { transmute(memory::get_proc_address(module, "il2cpp_free")?) };
        for (index, expected) in parameters.iter().enumerate() {
            let ty = unsafe { parameter(method, index as u32) };
            if ty.is_null() {
                return None;
            }
            let name = unsafe { (self.type_get_name)(ty) };
            if name.is_null() {
                return None;
            }
            let matches = unsafe { CStr::from_ptr(name) }.to_bytes() == expected.as_bytes();
            unsafe {
                free(name.cast_mut().cast());
            }
            if !matches {
                return None;
            }
        }
        Some(method)
    }
}
