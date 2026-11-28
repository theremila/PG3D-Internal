use super::WeaponSdk;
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
}
