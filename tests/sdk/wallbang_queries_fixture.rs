#![allow(dead_code)]
extern crate pg3d_math as unity;
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    ffi::c_void,
    ptr,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
};
use unity::{Ray, Vec3};

#[path = "../../src/core/raycast.rs"]
pub mod raycast_impl;
#[path = "../../src/core/wallbang.rs"]
pub mod wallbang_impl;
mod core {
    pub use crate::{raycast_impl as raycast, wallbang_impl as wallbang};
}
mod il2cpp {
    use super::*;
    #[derive(Default)]
    pub struct Il2CppApi {
        pub classifications: Cell<usize>,
    }
}
mod sdk {
    pub mod unity {
        pub mod wallbang {
            use crate::{Hit, il2cpp::Il2CppApi};
            pub struct WallbangPhysics {
                pub stride: usize,
                pub distance_offset: usize,
            }
            impl WallbangPhysics {
                pub unsafe fn is_environment(
                    &self,
                    api: &Il2CppApi,
                    hit: *mut std::ffi::c_void,
                ) -> bool {
                    // Managed lookups must not recursively authorize physics filtering.
                    assert!(!crate::core::wallbang::active());
                    api.classifications.set(api.classifications.get() + 1);
                    unsafe { (*hit.cast::<Hit>()).kind == 0 }
                }
            }
        }
    }
}
mod config {
    use super::*;
    thread_local! { pub static ENABLED: Cell<bool> = const { Cell::new(true) }; }
    pub struct Weapon {
        pub wallbang: bool,
    }
    pub struct Settings {
        pub weapon: Weapon,
    }
    pub struct Global;
    pub fn global() -> Global {
        Global
    }
    impl Global {
        pub fn read(&self) -> Settings {
            Settings {
                weapon: Weapon {
                    wallbang: ENABLED.get(),
                },
            }
        }
    }
}
use sdk::unity::wallbang::WallbangPhysics;
struct UnitySdk {
    wallbang_physics: Option<WallbangPhysics>,
}
struct Sdk {
    unity: UnitySdk,
}
struct Runtime {
    api: Option<il2cpp::Il2CppApi>,
    sdk: Option<Sdk>,
}
impl Runtime {
    fn api(&self) -> Option<&il2cpp::Il2CppApi> {
        self.api.as_ref()
    }
    fn sdk(&self) -> Option<&Sdk> {
        self.sdk.as_ref()
    }
}
struct HookState {
    runtime: Runtime,
    action_cleanup_requested: AtomicBool,
}
type FnRaycast = unsafe extern "C" fn(
    *const c_void,
    *const Ray,
    f32,
    *mut c_void,
    i32,
    i32,
    *const c_void,
) -> bool;
static INSTALLED: AtomicBool = AtomicBool::new(true);
static SERIAL: Mutex<()> = Mutex::new(());
thread_local! { static MENU: Cell<bool> = const { Cell::new(false) }; }
fn is_menu_open() -> bool {
    MENU.get()
}
#[path = "../../src/hook/gameplay/wallbang_queries.rs"]
mod queries;

#[repr(C, align(16))]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hit {
    kind: u32,
    payload: u32,
    distance: f32,
    tail: u32,
}
fn hit(kind: u32, distance: f32) -> Hit {
    Hit {
        kind,
        payload: 0x12345678,
        distance,
        tail: 0x87654321,
    }
}
#[repr(C)]
struct Array {
    data: *mut Hit,
    size: i32,
    flags: u32,
}
#[repr(C)]
struct Span {
    data: *mut Hit,
    length: i32,
}
fn state() -> HookState {
    INSTALLED.store(true, Ordering::Release);
    MENU.set(false);
    config::ENABLED.set(true);
    PLAN.with_borrow_mut(|p| *p = Plan::default());
    HookState {
        runtime: Runtime {
            api: Some(Default::default()),
            sdk: Some(Sdk {
                unity: UnitySdk {
                    wallbang_physics: Some(WallbangPhysics {
                        stride: 16,
                        distance_offset: 8,
                    }),
                },
            }),
        },
        action_cleanup_requested: AtomicBool::new(false),
    }
}
fn ray() -> Ray {
    Ray {
        origin: Vec3 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        },
        direction: Vec3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
    }
}
#[derive(Default)]
struct Plan {
    hits: VecDeque<Option<Hit>>,
    calls: Vec<(Option<Ray>, f32, usize, i32, i32, usize)>,
    repeat: Option<Hit>,
}
thread_local! { static PLAN: RefCell<Plan> = RefCell::new(Plan::default()); }
unsafe extern "C" fn original(
    scene: *const c_void,
    ray: *const Ray,
    max: f32,
    out: *mut c_void,
    mask: i32,
    trigger: i32,
    method: *const c_void,
) -> bool {
    PLAN.with_borrow_mut(|p| {
        p.calls.push((
            if ray.is_null() {
                None
            } else {
                Some(unsafe { ray.read_unaligned() })
            },
            max,
            scene as usize,
            mask,
            trigger,
            method as usize,
        ));
        let next = p.hits.pop_front().unwrap_or(p.repeat);
        if let Some(value) = next {
            if !out.is_null() {
                unsafe { out.cast::<Hit>().write_unaligned(value) };
            }
            true
        } else {
            false
        }
    })
}
fn plan(hits: &[Option<Hit>]) {
    PLAN.with_borrow_mut(|p| p.hits.extend(hits));
}
unsafe fn single(h: &HookState, ray: *const Ray, max: f32, out: *mut Hit) -> bool {
    unsafe {
        queries::single(
            h,
            original,
            0x10 as _,
            ray,
            max,
            out.cast(),
            0x1234,
            2,
            0x20 as _,
        )
    }
}
fn all(h: &HookState, hits: &mut [Hit], flags: u32) -> Array {
    let mut wrapper = Array {
        data: hits.as_mut_ptr(),
        size: hits.len() as i32,
        flags,
    };
    unsafe { queries::allpost(h, (&mut wrapper as *mut Array).cast()) };
    wrapper
}
fn nonalloc(h: &HookState, hits: &mut [Hit], count: i32) -> i32 {
    let mut wrapper = Span {
        data: hits.as_mut_ptr(),
        length: hits.len() as i32,
    };
    let kept = unsafe { queries::nonallocpost(h, (&mut wrapper as *mut Span).cast(), count) };
    assert_eq!(wrapper.length, hits.len() as i32);
    assert_eq!(wrapper.data, hits.as_mut_ptr());
    kept
}

#[test]
fn tls_restores_nested_disabled_unwind_and_thread_state() {
    use core::{
        raycast::InternalRaycastGuard,
        wallbang::{AttackScope, active},
    };
    assert!(!active());
    let outer = AttackScope::enter(true);
    assert!(active());
    {
        let _disabled = AttackScope::enter(false);
        assert!(!active());
        {
            let _inner = AttackScope::enter(true);
            assert!(active());
        }
        assert!(!active());
    }
    assert!(active());
    {
        let _internal = InternalRaycastGuard::enter();
        assert!(!active());
    }
    assert!(active());
    assert!(!std::thread::spawn(active).join().unwrap());
    assert!(
        std::panic::catch_unwind(|| {
            let _inner = AttackScope::enter(false);
            panic!("unwind");
        })
        .is_err()
    );
    assert!(active());
    drop(outer);
    assert!(!active());
}

#[test]
fn single_steps_walls_and_preserves_every_native_argument_and_target_payload() {
    let _lock = SERIAL.lock().unwrap();
    let h = state();
    let _scope = core::wallbang::AttackScope::enter(true);
    plan(&[Some(hit(0, 2.0)), Some(hit(0, 1.0)), Some(hit(1, 4.0))]);
    let mut out = hit(9, 0.0);
    assert!(unsafe { single(&h, &ray(), 20.0, &mut out) });
    assert_eq!(out.kind, 1);
    assert_eq!((out.payload, out.tail), (0x12345678, 0x87654321));
    assert!((out.distance - 7.1).abs() < 0.00001);
    PLAN.with_borrow(|p| {
        assert_eq!(p.calls.len(), 3);
        for (i, (r, max, scene, mask, trigger, method)) in p.calls.iter().enumerate() {
            assert_eq!((*scene, *mask, *trigger, *method), (0x10, 0x1234, 2, 0x20));
            let advance = [0.0, 2.05, 3.1][i];
            let r = r.unwrap();
            assert!((r.origin.x - (1.0 + advance)).abs() < 0.00001);
            assert!((*max - (20.0 - advance)).abs() < 0.00001);
            assert_eq!((r.origin.y, r.origin.z, r.direction.x), (2.0, 3.0, 1.0));
        }
    });
}

#[test]
fn single_confirmed_miss_keeps_original_buffer_and_handles_infinite_range() {
    let _lock = SERIAL.lock().unwrap();
    let h = state();
    let _scope = core::wallbang::AttackScope::enter(true);
    plan(&[Some(hit(0, 1.0)), None]);
    let mut out = hit(9, 0.0);
    assert!(!unsafe { single(&h, &ray(), f32::INFINITY, &mut out) });
    assert_eq!(out, hit(0, 1.0));
    assert_eq!(PLAN.with_borrow(|p| p.calls.len()), 2);
}

#[test]
fn single_exhaustion_and_invalid_continuations_keep_first_native_hit() {
    let _lock = SERIAL.lock().unwrap();
    for bad in [
        None,
        Some(f32::NAN),
        Some(f32::INFINITY),
        Some(-1.0),
        Some(1000.0),
    ] {
        let h = state();
        let _scope = core::wallbang::AttackScope::enter(true);
        plan(&[Some(hit(0, 1.0))]);
        PLAN.with_borrow_mut(|p| p.repeat = Some(hit(0, bad.unwrap_or(0.0))));
        let mut out = hit(9, 0.0);
        assert!(unsafe { single(&h, &ray(), 100.0, &mut out) });
        assert_eq!(out, hit(0, 1.0));
        assert_eq!(
            PLAN.with_borrow(|p| p.calls.len()),
            if bad.is_none() { 64 } else { 2 }
        );
    }
}

#[test]
fn single_invalid_initial_hits_rays_and_ranges_delegate_once() {
    let _lock = SERIAL.lock().unwrap();
    for (d, max, mut r) in [
        (f32::NAN, 10.0, ray()),
        (f32::INFINITY, 10.0, ray()),
        (-1.0, 10.0, ray()),
        (11.0, 10.0, ray()),
        (1.0, f32::NAN, ray()),
        (1.0, 0.0, ray()),
        (1.0, -1.0, ray()),
        (
            1.0,
            10.0,
            Ray {
                direction: Vec3::default(),
                ..ray()
            },
        ),
        (
            1.0,
            10.0,
            Ray {
                origin: Vec3 {
                    x: f32::NAN,
                    ..Vec3::default()
                },
                ..ray()
            },
        ),
        (
            1.0,
            10.0,
            Ray {
                direction: Vec3 {
                    x: 2.0,
                    ..Vec3::default()
                },
                ..ray()
            },
        ),
    ] {
        let h = state();
        let _scope = core::wallbang::AttackScope::enter(true);
        plan(&[Some(hit(0, d))]);
        let mut out = hit(9, 0.0);
        assert!(unsafe { single(&h, &mut r, max, &mut out) });
        assert_eq!(out.distance.to_bits(), d.to_bits());
        assert_eq!(PLAN.with_borrow(|p| p.calls.len()), 1);
    }
}

#[test]
fn all_compacts_only_environment_stably_and_preserves_native_ownership_flags() {
    let _lock = SERIAL.lock().unwrap();
    let h = state();
    let _scope = core::wallbang::AttackScope::enter(true);
    for flags in [2, 3] {
        let mut hits = [
            hit(0, 1.0),
            hit(1, 2.0),
            hit(0, 3.0),
            hit(2, 4.0),
            hit(0, f32::NAN),
            hit(0, -1.0),
        ];
        let wrapper = all(&h, &mut hits, flags);
        assert_eq!((wrapper.size, wrapper.flags), (4, flags));
        assert_eq!(wrapper.data, hits.as_mut_ptr());
        assert_eq!(&hits[..2], &[hit(1, 2.0), hit(2, 4.0)]);
        assert!(hits[2].distance.is_nan());
        assert_eq!(hits[3], hit(0, -1.0));
        let mut empty = [hit(0, 0.0); 3];
        assert_eq!(all(&h, &mut empty, flags).size, 0);
    }
    for flags in [0, 1, 4, 5, 6, u32::MAX] {
        let mut hits = [hit(0, 1.0), hit(1, 2.0)];
        let before = hits;
        let wrapper = all(&h, &mut hits, flags);
        assert_eq!((wrapper.size, wrapper.flags), (2, flags));
        assert_eq!(hits, before);
    }
}

#[test]
fn nonalloc_compacts_returned_prefix_only_and_keeps_capacity_and_tail() {
    let _lock = SERIAL.lock().unwrap();
    let h = state();
    let _scope = core::wallbang::AttackScope::enter(true);
    let mut hits = [
        hit(0, 1.0),
        hit(1, 2.0),
        hit(0, 3.0),
        hit(1, 4.0),
        hit(9, 5.0),
    ];
    assert_eq!(nonalloc(&h, &mut hits, 4), 2);
    assert_eq!(&hits[..2], &[hit(1, 2.0), hit(1, 4.0)]);
    assert_eq!(hits[4], hit(9, 5.0));
    for count in [-1, 0, 6, i32::MAX] {
        let before = hits;
        assert_eq!(nonalloc(&h, &mut hits, count), count);
        assert_eq!(hits, before);
    }
}

#[test]
fn malformed_wrappers_and_pointer_ranges_never_dereference_data() {
    let _lock = SERIAL.lock().unwrap();
    let h = state();
    let _scope = core::wallbang::AttackScope::enter(true);
    unsafe {
        queries::allpost(&h, ptr::null_mut());
    }
    assert_eq!(unsafe { queries::nonallocpost(&h, ptr::null_mut(), 1) }, 1);
    for (data, size) in [
        (ptr::null_mut(), 1),
        (ptr::null_mut(), 0),
        (4 as *mut Hit, -1),
        (4 as *mut Hit, 4097),
        (usize::MAX.wrapping_sub(3) as *mut Hit, 2),
        (1 as *mut Hit, 1),
    ] {
        let mut wrapper = Array {
            data,
            size,
            flags: 3,
        };
        unsafe {
            queries::allpost(&h, (&mut wrapper as *mut Array).cast());
        }
        assert_eq!((wrapper.data, wrapper.size, wrapper.flags), (data, size, 3));
        let mut span = Span { data, length: size };
        assert_eq!(
            unsafe { queries::nonallocpost(&h, (&mut span as *mut Span).cast(), 1) },
            1
        );
    }
    assert_eq!(h.runtime.api().unwrap().classifications.get(), 0);
}

#[test]
fn maximum_array_bound_is_supported() {
    let _lock = SERIAL.lock().unwrap();
    let h = state();
    let _scope = core::wallbang::AttackScope::enter(true);
    let mut hits = vec![hit(0, 1.0); 4096];
    hits[4095] = hit(1, 2.0);
    assert_eq!(all(&h, &mut hits, 3).size, 1);
    assert_eq!(hits[0], hit(1, 2.0));
    assert_eq!(h.runtime.api().unwrap().classifications.get(), 4096);
}

#[test]
fn every_gate_disables_all_query_shapes_and_preserves_original_results() {
    let _lock = SERIAL.lock().unwrap();
    for gate in 0..12 {
        let mut h = state();
        let _scope = core::wallbang::AttackScope::enter(gate != 0);
        let _internal = (gate == 1).then(core::raycast::InternalRaycastGuard::enter);
        match gate {
            2 => INSTALLED.store(false, Ordering::Release),
            3 => h.action_cleanup_requested.store(true, Ordering::Release),
            4 => MENU.set(true),
            5 => config::ENABLED.set(false),
            6 => h.runtime.api = None,
            7 => h.runtime.sdk = None,
            8 => h.runtime.sdk.as_mut().unwrap().unity.wallbang_physics = None,
            9 => {
                h.runtime
                    .sdk
                    .as_mut()
                    .unwrap()
                    .unity
                    .wallbang_physics
                    .as_mut()
                    .unwrap()
                    .stride = 65
            }
            10 => {
                h.runtime
                    .sdk
                    .as_mut()
                    .unwrap()
                    .unity
                    .wallbang_physics
                    .as_mut()
                    .unwrap()
                    .distance_offset = usize::MAX
            }
            11 => {
                h.runtime
                    .sdk
                    .as_mut()
                    .unwrap()
                    .unity
                    .wallbang_physics
                    .as_mut()
                    .unwrap()
                    .stride = 15
            }
            _ => {}
        }
        assert!(queries::option(&h).is_none(), "gate {gate}");
        let mut hits = [hit(0, 1.0), hit(1, 2.0)];
        assert_eq!(all(&h, &mut hits, 3).size, 2);
        assert_eq!(nonalloc(&h, &mut hits, 2), 2);
        assert_eq!(hits, [hit(0, 1.0), hit(1, 2.0)]);
        plan(&[Some(hit(0, 3.0))]);
        let mut out = hit(9, 0.0);
        assert!(unsafe { single(&h, &ray(), 10.0, &mut out) });
        assert_eq!(out, hit(0, 3.0));
        assert_eq!(PLAN.with_borrow(|p| p.calls.len()), 1);
    }
    INSTALLED.store(true, Ordering::Release);
}
