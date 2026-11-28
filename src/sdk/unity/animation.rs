use super::UnitySdk;
use crate::il2cpp::Il2CppApi;
use crate::il2cpp::Object;
use std::ptr;

impl UnitySdk {
    pub fn set_animator_float(
        &self,
        api: &Il2CppApi,
        animator: Object,
        mut id: i32,
        mut value: f32,
    ) {
        if let Some(method) = self.animator_set_float {
            unsafe {
                api.invoke(
                    method,
                    animator,
                    &mut [
                        (&mut id as *mut i32).cast(),
                        (&mut value as *mut f32).cast(),
                    ],
                )
            };
        }
    }

    pub fn set_animator_bool(
        &self,
        api: &Il2CppApi,
        animator: Object,
        mut id: i32,
        mut value: bool,
    ) {
        if let Some(method) = self.animator_set_bool {
            unsafe {
                api.invoke(
                    method,
                    animator,
                    &mut [
                        (&mut id as *mut i32).cast(),
                        (&mut value as *mut bool).cast(),
                    ],
                )
            };
        }
    }

    pub fn animator_state(&self, api: &Il2CppApi, animator: Object) -> Option<(bool, i32)> {
        let enabled = unsafe { api.invoke(self.animator_enabled?, animator, &mut []) };
        let culling = unsafe { api.invoke(self.animator_culling?, animator, &mut []) };
        Some((unsafe { api.unbox::<bool>(enabled) }?, unsafe {
            api.unbox::<i32>(culling)
        }?))
    }

    pub fn set_animator_state(
        &self,
        api: &Il2CppApi,
        animator: Object,
        mut enabled: bool,
        mut culling: i32,
    ) {
        if let Some(method) = self.animator_set_enabled {
            unsafe { api.invoke(method, animator, &mut [(&mut enabled as *mut bool).cast()]) };
        }
        if let Some(method) = self.animator_set_culling {
            unsafe { api.invoke(method, animator, &mut [(&mut culling as *mut i32).cast()]) };
        }
    }

    pub fn update_animator(&self, api: &Il2CppApi, animator: Object, mut dt: f32) {
        if let Some(method) = self.animator_update
            && (0.0..=0.1).contains(&dt)
        {
            unsafe { api.invoke(method, animator, &mut [(&mut dt as *mut f32).cast()]) };
        }
    }

    pub fn delta_time(&self, api: &Il2CppApi) -> Option<f32> {
        let result = unsafe { api.invoke(self.delta_time?, ptr::null_mut(), &mut []) };
        unsafe { api.unbox::<f32>(result) }
    }

    pub fn frame_count(&self, api: &Il2CppApi) -> Option<i32> {
        let result = unsafe { api.invoke(self.frame_count?, ptr::null_mut(), &mut []) };
        unsafe { api.unbox::<i32>(result) }
    }
}
