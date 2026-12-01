//! Exercises the production SDK against absent/destroyed managed-window fixtures.
#![allow(dead_code)]
use std::ffi::c_void;
type Object = *mut c_void;
type Field = usize;
type Method = usize;
struct Il2CppApi {
    window: Option<Object>,
    shown: Option<bool>,
    closable: Option<bool>,
}
impl Il2CppApi {
    fn static_field_object(&self, _: Field) -> Option<Object> {
        self.window
    }
    unsafe fn invoke(&self, method: Method, _: Object, _: &mut [Object]) -> Object {
        let value = if method == 1 {
            &self.shown
        } else {
            &self.closable
        };
        value.as_ref().map_or(std::ptr::null_mut(), |v| {
            (v as *const bool).cast_mut().cast()
        })
    }
    unsafe fn unbox<T: Copy>(&self, object: Object) -> Option<T> {
        if object.is_null() {
            None
        } else {
            Some(unsafe { object.cast::<T>().read() })
        }
    }
    unsafe fn invoke_checked(&self, _: Method, _: Object, _: &mut [Object]) -> bool {
        true
    }
}
struct AutomationSdk {
    respawn_instance: Option<Field>,
    respawn_is_shown: Option<Method>,
    respawn_can_close: Option<Method>,
    respawn_go_battle: Option<Method>,
}
#[path = "../../src/sdk/automation/respawn.rs"]
mod respawn;
fn sdk() -> AutomationSdk {
    AutomationSdk {
        respawn_instance: Some(1),
        respawn_is_shown: Some(1),
        respawn_can_close: Some(2),
        respawn_go_battle: Some(3),
    }
}
#[test]
fn destroyed_respawn_window_means_hidden_not_unknown() {
    let api = Il2CppApi {
        window: None,
        shown: None,
        closable: None,
    };
    assert_eq!(sdk().respawn_shown(&api), Some(false));
}
#[test]
fn missing_binding_is_not_confused_with_destroyed_window() {
    let api = Il2CppApi {
        window: None,
        shown: None,
        closable: None,
    };
    let mut sdk = sdk();
    sdk.respawn_instance = None;
    assert_eq!(sdk.respawn_shown(&api), None);
}
#[test]
fn shown_hidden_and_failed_invocation_are_distinct() {
    let mut api = Il2CppApi {
        window: Some(std::ptr::dangling_mut::<c_void>()),
        shown: Some(true),
        closable: Some(true),
    };
    assert_eq!(sdk().respawn_shown(&api), Some(true));
    api.shown = Some(false);
    assert_eq!(sdk().respawn_shown(&api), Some(false));
    api.shown = None;
    assert_eq!(sdk().respawn_shown(&api), None);
}
