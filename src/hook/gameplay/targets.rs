use super::*;

pub(super) fn begin_silent_cam(h: &HookState) -> Option<(Object, Quat)> {
    let (cam_pos, target) = commands::silent_target()?;
    let (api, sdk) = (h.runtime.api()?, h.runtime.sdk()?);
    let cam = sdk.camera.main_camera(api)?;
    let cam_tr = sdk.unity.component_transform(api, cam)?;
    let orig_rot = sdk.unity.transform_rotation(api, cam_tr)?;
    let look_rot = Quat::look_rotation(target.sub(cam_pos))?;
    sdk.unity.set_transform_rotation(api, cam_tr, look_rot);
    Some((cam_tr, orig_rot))
}

pub(super) fn end_silent_cam(h: &HookState, saved: Option<(Object, Quat)>) {
    if let Some((cam_tr, orig_rot)) = saved
        && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk())
    {
        sdk.unity.set_transform_rotation(api, cam_tr, orig_rot);
    }
}

pub(super) fn auto_fire_active() -> bool {
    if !INSTALLED.load(Ordering::Acquire) {
        return false;
    }
    let cfg = config::global().read();
    cfg.aim.enabled && cfg.aim.auto_fire && !cfg.menu_open && commands::fire_target_recent()
}
