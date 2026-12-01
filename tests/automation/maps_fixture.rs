//! Production map adapter with native-model and pooled-tab fixtures.
#![allow(dead_code)]
use std::{cell::Cell, ffi::c_void};
type Object = *mut c_void;
type Method = usize;
#[repr(C)]
struct Node {
    first: Object,
    second: Object,
    mode: i32,
}
mod memory {
    pub unsafe fn read<T: Copy>(address: usize) -> T {
        unsafe { (address as *const T).read_unaligned() }
    }
}
mod core {
    pub mod map_catalog {
        include!("../../src/core/map_catalog.rs");
    }
    pub mod matchmaking {
        pub fn hub_mode_for_game(mode: i32) -> Option<i32> {
            (mode == 2).then_some(1)
        }
    }
}
pub mod collections {
    use super::*;
    pub(crate) fn objects(_: &Il2CppApi, list: Object, _: usize) -> Option<Vec<Object>> {
        Some(unsafe { &*list.cast::<Vec<Object>>() }.clone())
    }
}
mod sdk {
    pub use super::collections;
}
struct Il2CppApi {
    virtual_calls: Cell<usize>,
}
impl Il2CppApi {
    fn object_class(&self, _: Object) -> Option<usize> {
        Some(1)
    }
    fn method_with_signature(&self, _: usize, name: &str, _: &[&str]) -> Option<Method> {
        match name {
            "get_Count" => Some(1),
            "get_Item" => Some(2),
            _ => None,
        }
    }
    fn virtual_method(&self, object: Object, _: Method) -> Option<Method> {
        if object.is_null() {
            return None;
        }
        self.virtual_calls.set(self.virtual_calls.get() + 1);
        Some(4)
    }
    unsafe fn invoke(&self, method: Method, object: Object, _: &mut [Object]) -> Object {
        assert_eq!(method, 4, "catalog must read model names, not pooled tabs");
        object
    }
    unsafe fn unbox<T: Copy>(&self, object: Object) -> Option<T> {
        (!object.is_null()).then(|| unsafe { object.cast::<T>().read() })
    }
    unsafe fn read_string(&self, object: Object) -> Option<String> {
        if object.is_null() {
            return None;
        }
        unsafe { &*object.cast::<Option<String>>() }.clone()
    }
    unsafe fn invoke_checked(&self, _: Method, _: Object, _: &mut [Object]) -> bool {
        true
    }
}
struct AutomationSdk {
    hub_selector: Option<usize>,
    map_selector: Option<usize>,
    map_tabs: Option<usize>,
    map_models: Option<usize>,
    map_mode: Option<usize>,
    map_mode_id: Option<usize>,
    map_model: Option<Method>,
    map_name: Option<Method>,
    map_click: Option<Method>,
}
#[path = "../../src/sdk/automation/maps.rs"]
mod maps;
#[test]
fn native_models_load_without_tabs_and_skip_uninitialized_names() {
    let mut names = [
        Some(" Classic Pool ".to_owned()),
        None,
        Some("Райский курорт".to_owned()),
    ];
    let mut entries: Vec<Object> = names
        .iter_mut()
        .map(|s| (s as *mut Option<String>).cast())
        .collect();
    entries.insert(0, std::ptr::null_mut());
    let mut mode = Node {
        first: std::ptr::null_mut(),
        second: std::ptr::null_mut(),
        mode: 1,
    };
    let mut selector = Node {
        first: (&mut entries as *mut Vec<Object>).cast(),
        second: (&mut mode as *mut Node).cast(),
        mode: 0,
    };
    let mut wrapper = Node {
        first: (&mut selector as *mut Node).cast(),
        second: std::ptr::null_mut(),
        mode: 0,
    };
    let mut hub = Node {
        first: (&mut wrapper as *mut Node).cast(),
        second: std::ptr::null_mut(),
        mode: 0,
    };
    let api = Il2CppApi {
        virtual_calls: Cell::new(0),
    };
    let game = AutomationSdk {
        hub_selector: Some(0),
        map_selector: Some(0),
        map_tabs: None,
        map_models: Some(0),
        map_mode: Some(std::mem::offset_of!(Node, second)),
        map_mode_id: Some(std::mem::offset_of!(Node, mode)),
        map_model: None,
        map_name: Some(3),
        map_click: None,
    };
    let hub_ptr = (&mut hub as *mut Node).cast();
    assert_eq!(
        game.map_names(&api, hub_ptr, 2),
        Some(vec!["Classic Pool".into(), "Райский курорт".into()])
    );
    assert_eq!(api.virtual_calls.get(), 3);
    mode.mode = 2;
    assert_eq!(mode.mode, 2);
    assert_eq!(game.map_names(&api, hub_ptr, 2), None);
    assert_eq!(
        api.virtual_calls.get(),
        3,
        "wrong-mode catalog must not be read"
    );
}
