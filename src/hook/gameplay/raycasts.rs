use super::*;

pub(super) fn maybe_redirect_ray(ray_ptr: *const Ray, max_dist: f32) -> Option<Ray> {
    if ray_ptr.is_null() || max_dist < 10.0 {
        return None;
    }
    let (cam_pos, target) = commands::silent_target()?;
    let mut ray = unsafe { *ray_ptr };
    // Only redirect rays originating near our camera/weapon (skip distant bots/ground checks).
    if ray.origin.distance(cam_pos) > 3.5 || ray.direction.y < -0.85 {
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
    let Some(h) = HOOKS.get() else {
        return false;
    };
    let Some(orig) = h.raycast_orig else {
        return false;
    };
    if INSTALLED.load(Ordering::Acquire)
        && let Some(redirected) = maybe_redirect_ray(ray, max_dist)
    {
        return unsafe {
            orig(
                scene,
                &redirected,
                max_dist,
                hit,
                mask,
                trigger,
                method_info,
            )
        };
    }
    unsafe { orig(scene, ray, max_dist, hit, mask, trigger, method_info) }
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
    let Some(h) = HOOKS.get() else {
        return;
    };
    let Some(orig) = h.raycast_all_orig else {
        return;
    };
    if INSTALLED.load(Ordering::Acquire)
        && let Some(redirected) = maybe_redirect_ray(ray, max_dist)
    {
        unsafe {
            orig(
                scene,
                &redirected,
                max_dist,
                mask,
                trigger,
                ret,
                method_info,
            )
        };
        return;
    }
    unsafe { orig(scene, ray, max_dist, mask, trigger, ret, method_info) };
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
    let Some(h) = HOOKS.get() else {
        return 0;
    };
    let Some(orig) = h.raycast_non_alloc_orig else {
        return 0;
    };
    if INSTALLED.load(Ordering::Acquire)
        && let Some(redirected) = maybe_redirect_ray(ray, max_dist)
    {
        return unsafe {
            orig(
                scene,
                &redirected,
                hits,
                max_dist,
                mask,
                trigger,
                method_info,
            )
        };
    }
    unsafe { orig(scene, ray, hits, max_dist, mask, trigger, method_info) }
}
