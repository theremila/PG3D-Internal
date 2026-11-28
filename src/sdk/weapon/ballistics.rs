use super::WeaponSdk;
use crate::il2cpp::Object;
use crate::memory;

const UNITY_GRAVITY: f32 = 9.81;

impl WeaponSdk {
    pub fn is_bazooka(&self, weapon: Object) -> bool {
        let Some(off) = self.bazooka else {
            return false;
        };
        if weapon.is_null() {
            return false;
        }
        unsafe { memory::read::<u8>(weapon as usize + off) != 0 }
    }

    pub fn rocket_num(&self, weapon: Object) -> i32 {
        let Some(off) = self.rocket_num else {
            return -1;
        };
        if weapon.is_null() {
            return -1;
        }
        unsafe { memory::read::<i32>(weapon as usize + off) }
    }

    pub fn rocket_weapon_num(&self, rocket: Object) -> Option<i32> {
        let weapon =
            unsafe { memory::read::<usize>(rocket as usize + self.rocket_weapon_off?) } as Object;
        if weapon.is_null() {
            None
        } else {
            Some(self.rocket_num(weapon))
        }
    }

    /// Reads `(speed, gravity)` directly from a live `Rocket`'s `RocketSettings`.
    pub fn rocket_ballistics(&self, rocket: Object) -> Option<(f32, f32)> {
        if rocket.is_null() {
            return None;
        }
        let settings_ptr =
            unsafe { memory::read::<usize>(rocket as usize + self.rocket_settings_off?) };
        if settings_ptr == 0 {
            return None;
        }
        let speed = unsafe { memory::read::<f32>(settings_ptr + self.rocket_start_force_off?) };
        if !speed.is_finite() || speed < 5.0 || speed > 300.0 {
            return None;
        }
        let use_gravity = self
            .rocket_use_gravity_off
            .is_some_and(|off| unsafe { memory::read::<u8>(settings_ptr + off) != 0 });
        Some((speed, if use_gravity { UNITY_GRAVITY } else { 0.0 }))
    }
}
