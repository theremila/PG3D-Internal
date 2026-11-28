use super::*;

pub(super) unsafe fn try_hook<T: Copy>(
    target: Option<*mut c_void>,
    detour: *mut c_void,
) -> (usize, Option<T>) {
    let Some(ptr) = target else {
        return (0, None);
    };
    let mut orig: *mut c_void = ptr::null_mut();
    if unsafe { MH_CreateHook(ptr, detour, &mut orig) }
        .ok()
        .is_ok()
    {
        (
            ptr as usize,
            Some(unsafe { std::mem::transmute_copy(&orig) }),
        )
    } else {
        (0, None)
    }
}

pub fn ensure_installed() {
    if INSTALLED.load(Ordering::Acquire) {
        return;
    }

    let mut runtime = GameRuntime::default();
    if !runtime.ensure_initialized() {
        return;
    }

    let Some(sdk) = runtime.sdk() else {
        return;
    };
    let set_fov_ptr = sdk.camera.set_fov_ptr;
    let player_update_ptr = sdk.player.update_ptr;
    let weapon_update_ptr = sdk.weapon.update_ptr;
    let rocket_update_ptr = sdk.weapon.rocket_update_ptr;
    let raycast_ptr = sdk.unity.raycast_ptr;
    let raycast_all_ptr = sdk.unity.raycast_all_ptr;
    let raycast_non_alloc_ptr = sdk.unity.raycast_non_alloc_ptr;

    unsafe {
        let mut set_fov_orig_ptr: *mut c_void = ptr::null_mut();
        if MH_CreateHook(
            set_fov_ptr,
            detour_set_fov as *const () as *mut c_void,
            &mut set_fov_orig_ptr,
        )
        .ok()
        .is_err()
        {
            return;
        }

        let mut player_update_orig_ptr: *mut c_void = ptr::null_mut();
        if MH_CreateHook(
            player_update_ptr,
            detour_player_update as *const () as *mut c_void,
            &mut player_update_orig_ptr,
        )
        .ok()
        .is_err()
        {
            return;
        }

        let (weapon_update_addr, weapon_update_orig) = try_hook::<FnWeaponUpdate>(
            weapon_update_ptr,
            detour_weapon_update as *const () as *mut c_void,
        );
        let (rocket_update_addr, rocket_update_orig) = try_hook::<FnRocketUpdate>(
            rocket_update_ptr,
            detour_rocket_update as *const () as *mut c_void,
        );
        let (raycast_addr, raycast_orig) =
            try_hook::<FnRaycast>(raycast_ptr, detour_raycast as *const () as *mut c_void);
        let (raycast_all_addr, raycast_all_orig) = try_hook::<FnRaycastAll>(
            raycast_all_ptr,
            detour_raycast_all as *const () as *mut c_void,
        );
        let (raycast_non_alloc_addr, raycast_non_alloc_orig) = try_hook::<FnRaycastNonAlloc>(
            raycast_non_alloc_ptr,
            detour_raycast_non_alloc as *const () as *mut c_void,
        );

        let (animation_late_addr, animation_late_orig) = try_hook::<FnPlayerUpdate>(
            sdk.player.animation_late_ptr,
            detour_animation_late as *const () as *mut c_void,
        );
        let (pre_cull_addr, pre_cull_orig) = try_hook::<FnPlayerUpdate>(
            sdk.camera.pre_cull_ptr,
            detour_pre_cull as *const () as *mut c_void,
        );
        let (skin_late_addr, skin_late_orig) = try_hook::<FnPlayerUpdate>(
            sdk.player.skin_late_update_ptr,
            detour_skin_late as *const () as *mut c_void,
        );
        let (character_move_addr, character_move_orig) = try_hook::<FnCharacterMove>(
            sdk.unity.character_move_ptr,
            detour_character_move as *const () as *mut c_void,
        );

        let _ = HOOKS.set(HookState {
            runtime,
            set_fov_addr: set_fov_ptr as usize,
            set_fov_orig: std::mem::transmute::<*mut c_void, FnSetFov>(set_fov_orig_ptr),
            player_update_addr: player_update_ptr as usize,
            player_update_orig: std::mem::transmute::<*mut c_void, FnPlayerUpdate>(
                player_update_orig_ptr,
            ),
            weapon_update_addr,
            weapon_update_orig,
            rocket_update_addr,
            rocket_update_orig,
            raycast_addr,
            raycast_orig,
            raycast_all_addr,
            raycast_all_orig,
            raycast_non_alloc_addr,
            raycast_non_alloc_orig,
            registry: Mutex::new(PlayerRegistry::default()),
            last_snapshot: Mutex::new(Instant::now() - Duration::from_secs(1)),
            started_at: Instant::now(),
            third_person_state: Mutex::new(crate::features::third_person::ThirdPerson::default()),
            animation_late_addr,
            animation_late_orig,
            animation_updates: AtomicU32::new(0),
            pre_cull_addr,
            pre_cull_orig,
            local_player: AtomicUsize::new(0),
            local_player_frame: AtomicI32::new(-1),
            skin_late_addr,
            skin_late_orig,
            auto_fire: Mutex::new(crate::features::auto_fire::AutoFire::default()),
            character_move_addr,
            character_move_orig,
            local_character: AtomicUsize::new(0),
            local_weapon: AtomicUsize::new(0),
            air_strafer: Mutex::new(crate::features::air_strafer::AirStrafer::default()),
            aa_angles: RwLock::new(None),
            jump_gate: Mutex::new(crate::features::air_strafer::JumpGate::default()),
            jitter_flip: AtomicBool::new(false),
        });

        let _ = MH_EnableHook(set_fov_ptr).ok();
        let _ = MH_EnableHook(player_update_ptr).ok();
        for addr in [
            animation_late_addr,
            pre_cull_addr,
            skin_late_addr,
            character_move_addr,
            weapon_update_addr,
            rocket_update_addr,
            raycast_addr,
            raycast_all_addr,
            raycast_non_alloc_addr,
        ] {
            if addr != 0 {
                let _ = MH_EnableHook(addr as *mut c_void).ok();
            }
        }
        INSTALLED.store(true, Ordering::Release);
    }
}

pub fn uninstall() {
    if !INSTALLED.swap(false, Ordering::AcqRel) {
        return;
    }
    set_silent_target(None);
    set_view_target(None);
    set_fire_target(false);
    if let Some(h) = HOOKS.get() {
        unsafe {
            for addr in [
                h.set_fov_addr,
                h.player_update_addr,
                h.animation_late_addr,
                h.pre_cull_addr,
                h.skin_late_addr,
                h.character_move_addr,
                h.weapon_update_addr,
                h.rocket_update_addr,
                h.raycast_addr,
                h.raycast_all_addr,
                h.raycast_non_alloc_addr,
            ] {
                if addr != 0 {
                    let _ = MH_DisableHook(addr as *mut c_void).ok();
                }
            }
        }
    }
    let deadline = Instant::now() + Duration::from_millis(250);
    while ACTIVE_CALLS.load(Ordering::Acquire) > 0 && Instant::now() < deadline {
        std::thread::yield_now();
    }
}
