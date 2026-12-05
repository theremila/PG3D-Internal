use super::*;
use crate::core::raycast;
use crate::game::prediction;

pub(super) fn maybe_redirect_ray(ray_ptr: *const Ray, max_dist: f32) -> Option<Ray> {
    if raycast::is_internal() || ray_ptr.is_null() || max_dist.is_nan() || max_dist < 10.0 {
        return None;
    }
    let silent = commands::silent_target()?;
    let target = silent.live_target()?;
    let mut ray = unsafe { *ray_ptr };
    if !prediction::should_redirect_ray(ray.origin, silent.shot_origin, target) {
        return None;
    }
    ray.direction = target.sub(ray.origin).normalize()?;
    Some(ray)
}

pub(super) unsafe extern "C" fn detour_raycast(
    scene: *const c_void,
    ray: *const Ray,
    max_dist: f32,
    hit: *mut c_void,
    mask: i32,
    trigger: i32,
    method_info: *const c_void,
) -> bool {
    let _guard = CallGuard::enter();
    let Some(orig) = HOOKS.get().and_then(|h| h.raycast_orig) else {
        return false;
    };
    let redirected = INSTALLED
        .load(Ordering::Acquire)
        .then(|| maybe_redirect_ray(ray, max_dist))
        .flatten();
    let active_ray = redirected.as_ref().map_or(ray, |r| r as *const Ray);
    let h = HOOKS.get().unwrap();
    unsafe {
        wallbang_queries::single(
            h,
            orig,
            scene,
            active_ray,
            max_dist,
            hit,
            mask,
            trigger,
            method_info,
        )
    }
}

pub(super) unsafe extern "C" fn detour_raycast_all(
    scene: *const c_void,
    ray: *const Ray,
    max_dist: f32,
    mask: i32,
    trigger: i32,
    ret: *mut c_void,
    method_info: *const c_void,
) {
    let _guard = CallGuard::enter();
    let Some(orig) = HOOKS.get().and_then(|h| h.raycast_all_orig) else {
        return;
    };
    let redirected = INSTALLED
        .load(Ordering::Acquire)
        .then(|| maybe_redirect_ray(ray, max_dist))
        .flatten();
    let active_ray = redirected.as_ref().map_or(ray, |r| r as *const Ray);
    unsafe { orig(scene, active_ray, max_dist, mask, trigger, ret, method_info) };
    unsafe { wallbang_queries::allpost(HOOKS.get().unwrap(), ret) };
}

pub(super) unsafe extern "C" fn detour_raycast_non_alloc(
    scene: *const c_void,
    ray: *const Ray,
    hits: *mut c_void,
    max_dist: f32,
    mask: i32,
    trigger: i32,
    method_info: *const c_void,
) -> i32 {
    let _guard = CallGuard::enter();
    let Some(orig) = HOOKS.get().and_then(|h| h.raycast_non_alloc_orig) else {
        return 0;
    };
    let redirected = INSTALLED
        .load(Ordering::Acquire)
        .then(|| maybe_redirect_ray(ray, max_dist))
        .flatten();
    let active_ray = redirected.as_ref().map_or(ray, |r| r as *const Ray);
    let count = unsafe {
        orig(
            scene,
            active_ray,
            hits,
            max_dist,
            mask,
            trigger,
            method_info,
        )
    };
    unsafe { wallbang_queries::nonallocpost(HOOKS.get().unwrap(), hits, count) }
}
