use super::UnitySdk;
use crate::il2cpp::Il2CppApi;
use crate::il2cpp::Object;
use std::ptr;

impl UnitySdk {
    pub fn animator_graph(&self, api: &Il2CppApi, animator: Object) -> Option<String> {
        let controller = unsafe { api.invoke(self.animator_controller?, animator, &mut []) };
        let controller_name = if controller.is_null() {
            None
        } else {
            let name = unsafe { api.invoke(self.object_name?, controller, &mut []) };
            unsafe { api.read_string(name) }
        };
        let array = unsafe { api.invoke(self.animator_parameters?, animator, &mut []) };
        let mut parameters = Vec::new();
        for index in 0..api.array_len(array).min(64) {
            let parameter = unsafe { api.array_get_obj(array, index) };
            if parameter.is_null() {
                continue;
            }
            let name = unsafe { api.invoke(self.parameter_name?, parameter, &mut []) };
            if name.is_null() {
                continue;
            }
            let hash =
                unsafe { api.invoke(self.animator_hash?, ptr::null_mut(), &mut [name.cast()]) };
            parameters.push((unsafe { api.read_string(name) }, unsafe {
                api.unbox::<i32>(hash)
            }));
        }
        Some(format!(
            "controller={controller_name:?} parameters={parameters:?}"
        ))
    }

    pub fn behaviour_enabled(&self, api: &Il2CppApi, object: Object) -> Option<bool> {
        let result = unsafe { api.invoke(self.behaviour_get_enabled?, object, &mut []) };
        unsafe { api.unbox::<bool>(result) }
    }
    pub fn set_behaviour_enabled(&self, api: &Il2CppApi, object: Object, mut enabled: bool) {
        if let Some(method) = self.behaviour_set_enabled {
            unsafe { api.invoke(method, object, &mut [(&mut enabled as *mut bool).cast()]) };
        }
    }
    pub fn animator_state(&self, api: &Il2CppApi, animator: Object) -> Option<(bool, i32)> {
        let enabled = unsafe { api.invoke(self.behaviour_get_enabled?, animator, &mut []) };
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
        if let Some(method) = self.behaviour_set_enabled {
            unsafe { api.invoke(method, animator, &mut [(&mut enabled as *mut bool).cast()]) };
        }
        if let Some(method) = self.animator_set_culling {
            unsafe { api.invoke(method, animator, &mut [(&mut culling as *mut i32).cast()]) };
        }
    }

    pub fn animator_sample(&self, api: &Il2CppApi, animator: Object) -> Option<(i32, f32)> {
        let mut layer = 0_i32;
        let result = unsafe {
            api.invoke(
                self.animator_sample?,
                animator,
                &mut [(&mut layer as *mut i32).cast()],
            )
        };
        // UnityEngine.AnimatorStateInfo: nine 32-bit fields, fullPathHash at 8, normalizedTime at 12.
        let fields = unsafe { api.unbox::<[u32; 9]>(result) }?;
        let time = f32::from_bits(fields[3]);
        time.is_finite().then_some((fields[2] as i32, time))
    }
    pub fn animator_float(&self, api: &Il2CppApi, animator: Object, mut id: i32) -> Option<f32> {
        let value = unsafe {
            api.invoke(
                self.animator_get_float?,
                animator,
                &mut [(&mut id as *mut i32).cast()],
            )
        };
        unsafe { api.unbox::<f32>(value) }
    }
    pub fn animator_bool(&self, api: &Il2CppApi, animator: Object, mut id: i32) -> Option<bool> {
        let value = unsafe {
            api.invoke(
                self.animator_get_bool?,
                animator,
                &mut [(&mut id as *mut i32).cast()],
            )
        };
        unsafe { api.unbox::<bool>(value) }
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
