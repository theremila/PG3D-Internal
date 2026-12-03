use std::ffi::{CStr, CString, c_void};

use hudhook::windows::Win32::Foundation::HMODULE;
use hudhook::windows::Win32::System::LibraryLoader::{
    GetModuleHandleA, GetProcAddress, LoadLibraryA,
};
use hudhook::windows::core::PCSTR;

/// Returns the base handle of a loaded module by ANSI name (e.g. `"GameAssembly.dll"`).
pub fn get_module_handle(name: &str) -> Option<HMODULE> {
    let c_name = CString::new(name).ok()?;
    let handle = unsafe { GetModuleHandleA(PCSTR(c_name.as_ptr().cast())) }.ok()?;
    if handle.is_invalid() {
        None
    } else {
        Some(handle)
    }
}

/// Loads (or retrieves) a module by ANSI name (e.g. `"winmm.dll"`).
pub fn load_library(name: &str) -> Option<HMODULE> {
    if let Some(handle) = get_module_handle(name) {
        return Some(handle);
    }
    let c_name = CString::new(name).ok()?;
    let handle = unsafe { LoadLibraryA(PCSTR(c_name.as_ptr().cast())) }.ok()?;
    if handle.is_invalid() {
        None
    } else {
        Some(handle)
    }
}

/// Resolves an exported symbol address from a loaded module.
pub fn get_proc_address(module: HMODULE, symbol: &str) -> Option<*const c_void> {
    let c_sym = CString::new(symbol).ok()?;
    let addr = unsafe { GetProcAddress(module, PCSTR(c_sym.as_ptr().cast())) }?;
    Some(addr as *const c_void)
}

/// Reads a value of type `T` from an arbitrary memory address.
///
/// # Safety
/// Caller must ensure `addr` is valid, readable, and properly aligned for `T`.
pub unsafe fn read<T: Copy>(addr: usize) -> T {
    unsafe { (addr as *const T).read() }
}

/// Writes a value of type `T` to an arbitrary memory address.
///
/// # Safety
/// Caller must ensure `addr` is valid, writable, and properly aligned for `T`.
pub unsafe fn write<T>(addr: usize, value: T) {
    unsafe { (addr as *mut T).write(value) }
}

/// Reads a null-terminated C string from a raw pointer if non-null.
///
/// # Safety
/// Caller must ensure `ptr` points to a valid null-terminated string.
pub unsafe fn read_cstr(ptr: *const i8) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    Some(
        unsafe { CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned(),
    )
}
