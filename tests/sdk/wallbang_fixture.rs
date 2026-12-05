#![allow(dead_code)]
use std::cell::Cell;
use std::ffi::c_void;
mod il2cpp {
    use super::*;
    pub type Object = *mut c_void;
    pub type Class = usize;
    pub type GcHandle = usize;
    #[derive(Default)]
    pub struct Il2CppApi {
        pub missing: bool,
        pub fail_retain: bool,
        pub retained: Cell<usize>,
    }
    impl Il2CppApi {
        pub fn field_offset(&self, _: Class, name: &str) -> Option<usize> {
            if self.missing {
                return None;
            }
            [
                "bulletBreakout",
                "bulletSuperBreakout",
                "railgunStopAtWall",
                "bazooka",
                "isMelee",
                "flamethrower",
                "snowStorm",
                "shocker",
                "isChargeOrbital",
                "isDash",
                "isSectorsAOE",
            ]
            .iter()
            .position(|field| *field == name)
        }
        pub fn retain_object(&self, object: Object) -> Option<GcHandle> {
            if self.fail_retain || object.is_null() {
                return None;
            }
            self.retained.set(self.retained.get() + 1);
            Some(object as usize)
        }
        pub fn retained_object(&self, handle: GcHandle) -> Option<Object> {
            Some(handle as Object)
        }
        pub fn release_object(&self, _: GcHandle) {
            self.retained.set(self.retained.get() - 1);
        }
    }
}
mod memory {
    pub unsafe fn read<T: Copy>(address: usize) -> T {
        unsafe { (address as *const T).read() }
    }
    pub unsafe fn write<T>(address: usize, value: T) {
        unsafe { (address as *mut T).write(value) }
    }
}
#[path = "../../src/core/damage.rs"]
mod damage;
mod core {
    pub(crate) use crate::damage;
}
#[path = "../../src/sdk/weapon/wallbang.rs"]
mod wallbang;
struct WeaponSdk {
    wallbang: Option<wallbang::WallbangBindings>,
}
fn sdk(api: &il2cpp::Il2CppApi) -> WeaponSdk {
    WeaponSdk {
        wallbang: wallbang::WallbangBindings::resolve(api, 1),
    }
}
fn object(weapon: &mut [u8; 11]) -> il2cpp::Object {
    weapon.as_mut_ptr().cast()
}

#[test]
fn scoped_penetration_restores_native_flags_and_nested_calls() {
    let api = il2cpp::Il2CppApi::default();
    let sdk = sdk(&api);
    for native in [[0, 0, 1], [1, 0, 0], [1, 1, 0]] {
        let mut weapon = [0; 11];
        weapon[..3].copy_from_slice(&native);
        let ptr = object(&mut weapon);
        let outer = sdk.begin_wallbang(&api, ptr).unwrap();
        assert_eq!(&weapon[..3], &[1, 1, 0]);
        let inner = sdk.begin_wallbang(&api, ptr).unwrap();
        drop(inner);
        assert_eq!(&weapon[..3], &[1, 1, 0]);
        drop(outer);
        assert_eq!(&weapon[..3], &native);
        assert_eq!(api.retained.get(), 0);
    }
}
#[test]
fn unsupported_weapons_and_missing_bindings_never_mutate_flags_or_prediction() {
    let api = il2cpp::Il2CppApi::default();
    let bindings = sdk(&api);
    for kind in 3..11 {
        let mut weapon = [0; 11];
        weapon[2] = 1;
        weapon[kind] = 1;
        let before = weapon;
        assert!(bindings.begin_wallbang(&api, object(&mut weapon)).is_none());
        let mut profile = core::damage::WeaponDamageProfile::default();
        bindings.wallbang_profile(object(&mut weapon), &mut profile);
        assert_eq!(profile.penetration, core::damage::WallPenetration::None);
        assert_eq!(weapon, before);
    }
    assert!(
        bindings
            .begin_wallbang(&api, std::ptr::null_mut())
            .is_none()
    );
    let api = il2cpp::Il2CppApi {
        missing: true,
        ..Default::default()
    };
    assert!(sdk(&api).wallbang.is_none());
}
#[test]
fn retain_failure_keeps_native_settings() {
    let api = il2cpp::Il2CppApi {
        fail_retain: true,
        ..Default::default()
    };
    let sdk = sdk(&api);
    let mut weapon = [0; 11];
    weapon[2] = 1;
    assert!(sdk.begin_wallbang(&api, object(&mut weapon)).is_none());
    assert_eq!(&weapon[..3], &[0, 0, 1]);
    assert_eq!(api.retained.get(), 0);
}
#[test]
fn aim_estimate_matches_super_breakout_without_ignoring_barriers_or_trace_cap() {
    use core::damage::{MAX_WALL_HITS, ShotPath, WallPenetration, WeaponDamageProfile};
    let api = il2cpp::Il2CppApi::default();
    let sdk = sdk(&api);
    let mut weapon = [0; 11];
    let mut profile = WeaponDamageProfile {
        base_damage: 100.0,
        ..Default::default()
    };
    sdk.wallbang_profile(object(&mut weapon), &mut profile);
    assert_eq!(profile.penetration, WallPenetration::SuperBreakout);
    assert_eq!(
        profile.estimate(
            false,
            Some(ShotPath {
                walls: 1,
                ..Default::default()
            })
        ),
        Some(100.0)
    );
    assert_eq!(
        profile.estimate(
            false,
            Some(ShotPath {
                walls: 2,
                ..Default::default()
            })
        ),
        Some(90.0)
    );
    assert_eq!(
        profile.estimate(
            false,
            Some(ShotPath {
                walls: 1,
                barriers: 1,
                ..Default::default()
            })
        ),
        Some(0.0)
    );
    assert_eq!(
        profile.estimate(
            false,
            Some(ShotPath {
                walls: MAX_WALL_HITS,
                ..Default::default()
            })
        ),
        Some(0.0)
    );
}
