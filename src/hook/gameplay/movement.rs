use super::*;

pub(super) unsafe extern "C" fn detour_character_move(
    this: Object,
    mut motion: Vec3,
    method_info: *const c_void,
) -> i32 {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else { return 0 };
    let Some(original) = h.character_move_orig else {
        return 0;
    };
    if this as usize != h.local_character.load(Ordering::Relaxed) {
        return unsafe { original(this, motion, method_info) };
    }
    if INSTALLED.load(Ordering::Acquire) {
        let enabled = {
            let cfg = config::global().read();
            cfg.player.infinite_jump && !cfg.menu_open
        };
        if enabled
            && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk())
            && let (Some(grounded), Some(dt), Some(frame)) = (
                sdk.unity.character_grounded(api, this),
                sdk.unity.delta_time(api),
                sdk.unity.frame_count(api),
            )
        {
            use hudhook::windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
            let held = unsafe { GetAsyncKeyState(0x20) as u16 & 0x8000 != 0 };
            let local = h.local_player.load(Ordering::Relaxed) as Object;
            let (jump_up_mult, fall_mult, max_neg_vy, max_pos_vy) = if !local.is_null() {
                sdk.player.jump_physics(local)
            } else {
                (1.0, 1.0, -35.0, 35.0)
            };
            let physics = crate::features::infinite_jump::JumpPhysics {
                jump_up_mult,
                fall_mult,
                max_neg_vy,
                max_pos_vy,
            };
            motion.y = h
                .infinite_jump
                .lock()
                .apply(motion.y, dt, frame, grounded, held, physics);
        } else {
            h.infinite_jump.lock().reset();
        }
    }
    let (enabled, speed_limit) = {
        let cfg = config::global().read();
        (
            cfg.player.air_strafe && !cfg.menu_open,
            cfg.player.air_speed,
        )
    };
    if INSTALLED.load(Ordering::Acquire)
        && enabled
        && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk())
        && let (Some(grounded), Some(dt), Some(frame)) = (
            sdk.unity.character_grounded(api, this),
            sdk.unity.delta_time(api),
            sdk.unity.frame_count(api),
        )
        && let Some(camera) = sdk.camera.main_camera(api)
        && let Some(transform) = sdk.unity.component_transform(api, camera)
        && let Some(rotation) = sdk.unity.transform_rotation(api, transform)
    {
        use hudhook::windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
        let down = |key| unsafe { GetAsyncKeyState(key) as u16 & 0x8000 != 0 };
        let forward_input = i32::from(down(0x57)) - i32::from(down(0x53));
        let side_input = i32::from(down(0x44)) - i32::from(down(0x41));
        let forward = Vec3 {
            y: 0.0,
            ..rotation.forward()
        };
        if let Some(forward) = forward.normalize() {
            let right = Vec3 {
                x: forward.z,
                y: 0.0,
                z: -forward.x,
            };
            let direction = forward
                .scale(forward_input as f32)
                .add(right.scale(side_input as f32));
            motion = h.air_strafer.lock().apply(
                motion,
                crate::features::air_strafer::AirMoveInput {
                    direction,
                    dt,
                    frame,
                    grounded,
                    jump_held: down(0x20),
                    speed_limit,
                },
            );
        }
    } else {
        h.air_strafer.lock().reset();
    }
    unsafe { original(this, motion, method_info) }
}
