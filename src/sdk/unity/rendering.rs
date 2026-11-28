use super::UnitySdk;
use crate::il2cpp::Il2CppApi;
use crate::il2cpp::Object;
use std::ffi::c_void;
use std::ptr;

impl UnitySdk {
    pub fn renderer_textures(&self, api: &Il2CppApi, renderer: Object) -> Vec<usize> {
        let (Some(materials), Some(texture)) = (self.shared_materials, self.main_texture) else {
            return Vec::new();
        };
        let array = unsafe { api.invoke(materials, renderer, &mut []) };
        (0..api.array_len(array).min(64))
            .map(|index| {
                let material = unsafe { api.array_get_obj(array, index) };
                if material.is_null() {
                    0
                } else {
                    (unsafe { api.invoke(texture, material, &mut []) }) as usize
                }
            })
            .collect()
    }

    pub fn renderers(&self, api: &Il2CppApi, object: Object) -> Vec<Object> {
        let (Some(method), Some(renderer_type)) = (self.get_components, self.renderer_type) else {
            return Vec::new();
        };
        if object.is_null() {
            return Vec::new();
        }
        let mut typed = false;
        let mut recursive = true;
        let mut inactive = true;
        let mut reverse = false;
        let mut args = [
            renderer_type as *mut c_void,
            (&mut typed as *mut bool).cast(),
            (&mut recursive as *mut bool).cast(),
            (&mut inactive as *mut bool).cast(),
            (&mut reverse as *mut bool).cast(),
            ptr::null_mut(),
        ];
        let array = unsafe { api.invoke(method, object, &mut args) };
        (0..api.array_len(array).min(256))
            .map(|i| unsafe { api.array_get_obj(array, i) })
            .filter(|obj| !obj.is_null())
            .collect()
    }

    pub fn renderer_state(&self, api: &Il2CppApi, object: Object) -> Option<(bool, i32)> {
        let enabled = unsafe { api.invoke(self.renderer_enabled?, object, &mut []) };
        let shadow = unsafe { api.invoke(self.renderer_shadow?, object, &mut []) };
        Some((unsafe { api.unbox::<bool>(enabled) }?, unsafe {
            api.unbox::<i32>(shadow)
        }?))
    }

    pub fn set_renderer_state(
        &self,
        api: &Il2CppApi,
        object: Object,
        mut enabled: bool,
        mut shadow: i32,
    ) {
        if let Some(method) = self.renderer_set_enabled {
            unsafe { api.invoke(method, object, &mut [(&mut enabled as *mut bool).cast()]) };
        }
        if let Some(method) = self.renderer_set_shadow {
            unsafe { api.invoke(method, object, &mut [(&mut shadow as *mut i32).cast()]) };
        }
    }

    pub fn component_layer(&self, api: &Il2CppApi, component: Object) -> Option<i32> {
        let get_go = self.comp_get_game_object?;
        let get_layer = self.game_object_get_layer?;
        let go = unsafe { api.invoke(get_go, component, &mut []) };
        if go.is_null() {
            return None;
        }
        let res = unsafe { api.invoke(get_layer, go, &mut []) };
        unsafe { api.unbox::<i32>(res) }
    }

    pub fn screen_height(&self, api: &Il2CppApi) -> f32 {
        let res = unsafe { api.invoke(self.screen_get_height, ptr::null_mut(), &mut []) };
        unsafe { api.unbox::<i32>(res) }.unwrap_or(1080) as f32
    }

    pub fn text_mesh_text(&self, api: &Il2CppApi, text_mesh: Object) -> Option<String> {
        if text_mesh.is_null() {
            return None;
        }
        let get_text = self.text_mesh_get_text?;
        let str_obj = unsafe { api.invoke(get_text, text_mesh, &mut []) };
        let raw = unsafe { api.read_string(str_obj) }?;
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_owned())
        }
    }
}
