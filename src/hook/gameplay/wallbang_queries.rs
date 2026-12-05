//! Physics fallback for every ray path executed inside an authorized AttackScope.
use super::{FnRaycast, HookState, INSTALLED, config, is_menu_open};
use crate::{
    core::{raycast::InternalRaycastGuard, wallbang},
    il2cpp::Il2CppApi,
    sdk::unity::wallbang::WallbangPhysics,
    unity::{Ray, Vec3},
};
use std::{ffi::c_void, ptr, sync::atomic::Ordering};

const MAX_HITS: usize = 4096;
const MAX_QUERIES: usize = 64;
const SURFACE_STEP: f32 = 0.05;

#[repr(C)]
struct BlittableArrayWrapper {
    data: *mut u8,
    size: i32,
    flags: u32,
}

#[repr(C)]
struct ManagedSpanWrapper {
    data: *mut u8,
    length: i32,
}

#[repr(align(16))]
struct HitBuffer([u8; 64]);

/// Shared gate for single, all and nonalloc queries; no weapon/path heuristics.
pub(super) fn option(h: &HookState) -> Option<(&Il2CppApi, &WallbangPhysics)> {
    if !wallbang::active()
        || !INSTALLED.load(Ordering::Acquire)
        || h.action_cleanup_requested.load(Ordering::Acquire)
        || is_menu_open()
        || !config::global().read().weapon.wallbang
    {
        return None;
    }
    let api = h.runtime.api()?;
    let bindings = h.runtime.sdk()?.unity.wallbang_physics.as_ref()?;
    if !(4..=64).contains(&bindings.stride)
        || !bindings.stride.is_multiple_of(align_of::<f32>())
        || bindings.distance_offset.checked_add(size_of::<f32>())? > bindings.stride
    {
        return None;
    }
    Some((api, bindings))
}

// Arithmetic/alignment checks cannot establish allocation liveness. The hook ABI
// must supply live native storage covering the advertised POD elements.
fn valid_buffer(data: *mut u8, count: i32, stride: usize) -> bool {
    if count <= 0
        || count as usize > MAX_HITS
        || !(4..=64).contains(&stride)
        || !stride.is_multiple_of(align_of::<f32>())
        || data.is_null()
        || !(data as usize).is_multiple_of(align_of::<f32>())
    {
        return false;
    }
    let Some(bytes) = (count as usize).checked_mul(stride) else {
        return false;
    };
    bytes <= isize::MAX as usize && (data as usize).checked_add(bytes).is_some()
}

fn finite(v: Vec3) -> bool {
    v.x.is_finite() && v.y.is_finite() && v.z.is_finite()
}

unsafe fn distance(bindings: &WallbangPhysics, hit: *mut u8) -> f32 {
    unsafe {
        hit.add(bindings.distance_offset)
            .cast::<f32>()
            .read_unaligned()
    }
}

unsafe fn environment(api: &Il2CppApi, bindings: &WallbangPhysics, hit: *mut u8) -> bool {
    let d = unsafe { distance(bindings, hit) };
    if !d.is_finite() || d < 0.0 {
        return false;
    }
    let _internal = InternalRaycastGuard::enter();
    unsafe { bindings.is_environment(api, hit.cast()) }
}

/// Original ABI arguments follow `h, original` unchanged. The caller retains its
/// first native hit until a confirmed miss or a validated protected hit is found.
/// # Safety
/// All pointers and `original` must satisfy FnRaycast's native ABI and lifetimes.
#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn single(
    h: &HookState,
    original: FnRaycast,
    scene: *const c_void,
    ray: *const Ray,
    max_dist: f32,
    hit: *mut c_void,
    mask: i32,
    trigger: i32,
    method_info: *const c_void,
) -> bool {
    let found = unsafe { original(scene, ray, max_dist, hit, mask, trigger, method_info) };
    if !found {
        return false;
    }
    let Some((api, bindings)) = option(h) else {
        return true;
    };
    if ray.is_null()
        || !valid_buffer(hit.cast(), 1, bindings.stride)
        || max_dist.is_nan()
        || max_dist <= 0.0
    {
        return true;
    }
    let initial = unsafe { ray.read_unaligned() };
    // The injected Unity API expects a unit ray. Never change the meaning of an
    // invalid/nonunit native query by normalizing it only for subsequent calls.
    if !finite(initial.origin)
        || !finite(initial.direction)
        || (initial.direction.len_sq() - 1.0).abs() > 0.0001
    {
        return true;
    }
    let mut buffer = HitBuffer([0; 64]);
    unsafe { ptr::copy_nonoverlapping(hit.cast::<u8>(), buffer.0.as_mut_ptr(), bindings.stride) };
    let mut current = initial;
    let mut travelled = 0.0_f32;
    let mut remaining = max_dist;
    for query in 0..MAX_QUERIES {
        let d = unsafe { distance(bindings, buffer.0.as_mut_ptr()) };
        let total = travelled + d;
        if !d.is_finite() || d < 0.0 || d > remaining || !total.is_finite() {
            return true;
        }
        if !unsafe { environment(api, bindings, buffer.0.as_mut_ptr()) } {
            if query != 0 {
                unsafe {
                    buffer
                        .0
                        .as_mut_ptr()
                        .add(bindings.distance_offset)
                        .cast::<f32>()
                        .write_unaligned(total);
                    ptr::copy_nonoverlapping(buffer.0.as_ptr(), hit.cast::<u8>(), bindings.stride);
                }
            }
            return true;
        }
        if query + 1 == MAX_QUERIES {
            return true;
        }
        let next = total + SURFACE_STEP;
        if !next.is_finite() || next <= travelled || next >= max_dist {
            return true;
        }
        let origin = initial.origin.add(initial.direction.scale(next));
        if !finite(origin) || origin.sub(current.origin).len_sq() == 0.0 {
            return true;
        }
        travelled = next;
        remaining = max_dist - travelled;
        current.origin = origin;
        buffer.0.fill(0);
        if !unsafe {
            original(
                scene,
                &current,
                remaining,
                buffer.0.as_mut_ptr().cast(),
                mask,
                trigger,
                method_info,
            )
        } {
            return false;
        }
    }
    true
}

/// Stable POD compaction: only positively classified environment hits disappear.
unsafe fn compact(api: &Il2CppApi, bindings: &WallbangPhysics, data: *mut u8, count: i32) -> i32 {
    let mut kept = 0;
    for index in 0..count as usize {
        let source = unsafe { data.add(index * bindings.stride) };
        if !unsafe { environment(api, bindings, source) } {
            if kept != index {
                unsafe { ptr::copy(source, data.add(kept * bindings.stride), bindings.stride) };
            }
            kept += 1;
        }
    }
    kept as i32
}

/// Postfilter Unity 6000's BlittableArrayWrapper. Only flags 2 and 3 contain
/// supported native POD storage; preserve pointer, flags and allocation ownership.
/// # Safety
/// `ret` is null or a live writable wrapper, with live storage of `size` hits.
pub(super) unsafe fn allpost(h: &HookState, ret: *mut c_void) {
    let Some((api, bindings)) = option(h) else {
        return;
    };
    if ret.is_null() {
        return;
    }
    let wrapper = ret.cast::<BlittableArrayWrapper>();
    let data = unsafe { ptr::addr_of!((*wrapper).data).read_unaligned() };
    let count = unsafe { ptr::addr_of!((*wrapper).size).read_unaligned() };
    let flags = unsafe { ptr::addr_of!((*wrapper).flags).read_unaligned() };
    if !matches!(flags, 2 | 3) || !valid_buffer(data, count, bindings.stride) {
        return;
    }
    let kept = unsafe { compact(api, bindings, data, count) };
    unsafe { ptr::addr_of_mut!((*wrapper).size).write_unaligned(kept) };
}

/// Postfilter the returned prefix of a ManagedSpanWrapper; capacity is unchanged.
/// # Safety
/// `hits` is null or a live readable wrapper with writable storage of `length` hits.
pub(super) unsafe fn nonallocpost(h: &HookState, hits: *mut c_void, count: i32) -> i32 {
    let Some((api, bindings)) = option(h) else {
        return count;
    };
    if hits.is_null() {
        return count;
    }
    let wrapper = hits.cast::<ManagedSpanWrapper>();
    let data = unsafe { ptr::addr_of!((*wrapper).data).read_unaligned() };
    let capacity = unsafe { ptr::addr_of!((*wrapper).length).read_unaligned() };
    if count <= 0 || count > capacity || !valid_buffer(data, capacity, bindings.stride) {
        return count;
    }
    unsafe { compact(api, bindings, data, count) }
}
