use super::UnitySdk;
use crate::il2cpp::Il2CppApi;
use crate::il2cpp::Object;
use crate::unity::{Bounds, Vec3};
use std::ptr;

impl UnitySdk {
    pub fn collider_bounds_center(&self, api: &Il2CppApi, collider: Object) -> Option<Vec3> {
        if collider.is_null() {
            return None;
        }
        let res = unsafe { api.invoke(self.collider_get_bounds?, collider, &mut []) };
        let bounds = unsafe { api.unbox::<Bounds>(res) }?;
        if bounds.center.len().is_finite() {
            Some(bounds.center)
        } else {
            None
        }
    }

    pub fn character_grounded(&self, api: &Il2CppApi, character: Object) -> Option<bool> {
        let result = unsafe { api.invoke(self.character_is_grounded?, character, &mut []) };
        unsafe { api.unbox::<bool>(result) }
    }

    pub fn fixed_delta_time(&self, api: &Il2CppApi) -> f32 {
        let Some(method) = self.fixed_delta_time else {
            return 0.02;
        };
        let res = unsafe { api.invoke(method, ptr::null_mut(), &mut []) };
        unsafe { api.unbox::<f32>(res) }
            .filter(|v| v.is_finite() && *v > 0.001 && *v < 0.25)
            .unwrap_or(0.02)
    }

    pub fn rigidbody_mass(&self, api: &Il2CppApi, rigidbody: Object) -> f32 {
        if rigidbody.is_null() {
            return 1.0;
        }
        let Some(method) = self.rigidbody_get_mass else {
            return 1.0;
        };
        let res = unsafe { api.invoke(method, rigidbody, &mut []) };
        unsafe { api.unbox::<f32>(res) }
            .filter(|v| v.is_finite() && *v > 0.01 && *v < 1000.0)
            .unwrap_or(1.0)
    }

    pub fn rigidbody_use_gravity(&self, api: &Il2CppApi, rigidbody: Object) -> Option<bool> {
        if rigidbody.is_null() {
            return None;
        }
        let res = unsafe { api.invoke(self.rigidbody_get_use_gravity?, rigidbody, &mut []) };
        unsafe { api.unbox::<bool>(res) }
    }
}
