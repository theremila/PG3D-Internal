use super::WeaponSdk;
use crate::il2cpp::Il2CppApi;
use crate::il2cpp::Object;
use crate::memory;

impl WeaponSdk {
    pub fn auto_fire_charge_time(&self, weapon: Object) -> Option<f32> {
        let charging = unsafe { memory::read::<bool>(weapon as usize + self.is_charging?) };
        if !charging {
            return None;
        }
        let time = unsafe { memory::read::<f32>(weapon as usize + self.charge_time?) };
        (time.is_finite() && time >= 0.0).then_some(time.max(0.02))
    }

    pub fn auto_fire_interval(&self, api: &Il2CppApi, weapon: Object) -> f32 {
        if weapon.is_null() {
            return 0.1;
        }
        let charging = self
            .is_charging
            .is_some_and(|offset| unsafe { memory::read::<bool>(weapon as usize + offset) });
        let rate = self
            .shot_interval
            .and_then(|method| {
                let value = unsafe { api.invoke(method, weapon, &mut []) };
                unsafe { api.unbox::<f32>(value) }
            })
            .filter(|value| value.is_finite() && *value > 0.0)
            .unwrap_or(0.2);
        let charge = if charging {
            self.charge_time
                .map(|offset| unsafe { memory::read::<f32>(weapon as usize + offset) })
                .unwrap_or(0.0)
        } else {
            0.0
        };
        rate.max(charge).clamp(0.02, 10.0)
    }
}
