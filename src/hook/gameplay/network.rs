use super::*;

pub(super) unsafe extern "C" fn detour_synch_serialize(
    this: Object,
    stream: Object,
    info: *const c_void,
    method_info: *const c_void,
) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };
    let Some(original) = h.synch_serialize_orig else {
        return;
    };
    let pose = (|| {
        let (enabled, pitch_enabled) = {
            let cfg = config::global().read();
            (
                cfg.anti_aim.enabled,
                cfg.anti_aim.pitch != AntiAimPitch::Off,
            )
        };
        if !INSTALLED.load(Ordering::Acquire) || !enabled {
            return None;
        }
        let (api, sdk) = (h.runtime.api()?, h.runtime.sdk()?);
        if !sdk.player.stream_is_writing(stream) {
            return None;
        }
        let player = sdk.player.synch_player(this)?;
        if !sdk.player.is_local(player) || sdk.player.is_dead(api, player) {
            return None;
        }
        let (pitch, yaw) = (*h.aa_angles.read())?;
        let body = sdk.player.synch_body_transform(this)?;
        let camera = sdk.player.camera_rotation_broadcast(player)?;
        if body == camera {
            return None;
        }
        let body_rotation = sdk.unity.transform_local_rotation(api, body)?;
        let camera_rotation = sdk.unity.transform_local_rotation(api, camera)?;
        let (send_body, send_camera) = crate::game::anti_aim::network_pose(
            body_rotation,
            camera_rotation,
            pitch_enabled.then_some(pitch),
            yaw,
        )?;
        sdk.unity.set_transform_local_rotation(api, body, send_body);
        sdk.unity
            .set_transform_local_rotation(api, camera, send_camera);
        Some((body, camera, body_rotation, camera_rotation))
    })();
    unsafe {
        original(this, stream, info, method_info);
    }
    if let Some((body, camera, body_rotation, camera_rotation)) = pose
        && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk())
    {
        sdk.unity
            .set_transform_local_rotation(api, camera, camera_rotation);
        sdk.unity
            .set_transform_local_rotation(api, body, body_rotation);
    }
}
