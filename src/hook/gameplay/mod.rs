use std::ffi::c_void;
use std::ptr;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use hudhook::mh::{MH_CreateHook, MH_DisableHook, MH_EnableHook};
use parking_lot::{Mutex, RwLock};

use crate::core::config::{self, AntiAimPitch, AntiAimYaw};
use crate::game::runtime::GameRuntime;
use crate::game::state::PlayerRegistry;
use crate::il2cpp::Object;
use crate::unity::{Quat, Ray, Vec3};

type FnCharacterMove = unsafe extern "C" fn(Object, Vec3, *const c_void) -> i32;

type FnSetFov = unsafe extern "C" fn(Object, f32, *const c_void);
type FnPlayerUpdate = unsafe extern "C" fn(Object, *const c_void);
type FnWeaponUpdate = unsafe extern "C" fn(Object, *const c_void);
type FnRocketUpdate = unsafe extern "C" fn(Object, *const c_void);

// PhysicsScene::Internal_Raycast_Injected(in PhysicsScene, in Ray, float maxDist, ref RaycastHit, int mask, QueryTriggerInteraction)
type FnRaycast = unsafe extern "C" fn(
    *const c_void,
    *const Ray,
    f32,
    *mut c_void,
    i32,
    i32,
    *const c_void,
) -> bool;

// Physics::Internal_RaycastAll_Injected(in PhysicsScene, in Ray, float maxDist, int mask, QueryTriggerInteraction, out BlittableArrayWrapper)
type FnRaycastAll =
    unsafe extern "C" fn(*const c_void, *const Ray, f32, i32, i32, *mut c_void, *const c_void);

// PhysicsScene::Internal_RaycastNonAlloc_Injected(in PhysicsScene, in Ray, ref ManagedSpanWrapper, float maxDist, int mask, QueryTriggerInteraction)
type FnRaycastNonAlloc = unsafe extern "C" fn(
    *const c_void,
    *const Ray,
    *mut c_void,
    f32,
    i32,
    i32,
    *const c_void,
) -> i32;

struct HookState {
    runtime: GameRuntime,
    set_fov_addr: usize,
    set_fov_orig: FnSetFov,
    player_update_addr: usize,
    player_update_orig: FnPlayerUpdate,
    weapon_update_addr: usize,
    weapon_update_orig: Option<FnWeaponUpdate>,
    rocket_update_addr: usize,
    rocket_update_orig: Option<FnRocketUpdate>,
    raycast_addr: usize,
    raycast_orig: Option<FnRaycast>,
    raycast_all_addr: usize,
    raycast_all_orig: Option<FnRaycastAll>,
    raycast_non_alloc_addr: usize,
    raycast_non_alloc_orig: Option<FnRaycastNonAlloc>,
    registry: Mutex<PlayerRegistry>,
    last_snapshot: Mutex<Instant>,
    started_at: Instant,
    third_person_state: Mutex<crate::features::third_person::ThirdPerson>,
    animation_late_addr: usize,
    animation_late_orig: Option<FnPlayerUpdate>,
    animation_updates: AtomicU32,
    pre_cull_addr: usize,
    pre_cull_orig: Option<FnPlayerUpdate>,
    local_player: AtomicUsize,
    local_player_frame: AtomicI32,
    skin_late_addr: usize,
    skin_late_orig: Option<FnPlayerUpdate>,
    auto_fire: Mutex<crate::features::auto_fire::AutoFire>,
    character_move_addr: usize,
    character_move_orig: Option<FnCharacterMove>,
    local_character: AtomicUsize,
    local_weapon: AtomicUsize,
    air_strafer: Mutex<crate::features::air_strafer::AirStrafer>,
    aa_angles: RwLock<Option<(f32, f32)>>,
    jump_gate: Mutex<crate::features::air_strafer::JumpGate>,
    jitter_flip: AtomicBool,
}

static HOOKS: OnceLock<HookState> = OnceLock::new();
static INSTALLED: AtomicBool = AtomicBool::new(false);
static ACTIVE_CALLS: AtomicU32 = AtomicU32::new(0);

struct CallGuard;

impl CallGuard {
    fn enter() -> Self {
        ACTIVE_CALLS.fetch_add(1, Ordering::AcqRel);
        Self
    }
}

impl Drop for CallGuard {
    fn drop(&mut self) {
        ACTIVE_CALLS.fetch_sub(1, Ordering::AcqRel);
    }
}

mod install;
mod movement;
mod player;
mod raycasts;
mod targets;
mod visuals;
mod weapons;

use crate::game::commands;
pub use crate::game::commands::{set_fire_target, set_silent_target, set_view_target};
pub use crate::game::snapshots::snapshot_lock;
pub use install::{ensure_installed, uninstall};
use movement::detour_character_move;
use player::detour_player_update;
use raycasts::{detour_raycast, detour_raycast_all, detour_raycast_non_alloc};
use targets::{auto_fire_active, begin_silent_cam, end_silent_cam};
use visuals::{detour_animation_late, detour_pre_cull, detour_set_fov, detour_skin_late};
use weapons::{detour_rocket_update, detour_weapon_update};
