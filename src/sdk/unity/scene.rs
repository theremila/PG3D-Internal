use super::UnitySdk;
use crate::il2cpp::Il2CppApi;
use crate::il2cpp::Object;
use crate::unity::Quat;
use crate::unity::Vec3;
use std::ffi::c_void;

impl UnitySdk {
    pub fn game_object_active_in_hierarchy(&self, api: &Il2CppApi, object: Object) -> Option<bool> {
        if object.is_null() {
            return None;
        }
        let value = unsafe { api.invoke(self.game_object_active_hierarchy?, object, &mut []) };
        unsafe { api.unbox::<bool>(value) }
    }

    pub fn game_object_active(&self, api: &Il2CppApi, object: Object) -> Option<bool> {
        if object.is_null() {
            return None;
        }
        let result = unsafe { api.invoke(self.game_object_active?, object, &mut []) };
        unsafe { api.unbox::<bool>(result) }
    }

    pub fn transform_parent(&self, api: &Il2CppApi, transform: Object) -> Option<Object> {
        let parent = unsafe { api.invoke(self.transform_get_parent?, transform, &mut []) };
        if parent.is_null() { None } else { Some(parent) }
    }

    pub fn transform_is_ancestor(
        &self,
        api: &Il2CppApi,
        ancestor: Object,
        mut child: Object,
    ) -> bool {
        for _ in 0..64 {
            if child == ancestor {
                return true;
            }
            let Some(parent) = self.transform_parent(api, child) else {
                return false;
            };
            child = parent;
        }
        false
    }

    pub fn model_ancestors(&self, api: &Il2CppApi, object: Object, root: Object) -> Vec<Object> {
        let Some(mut transform) = self.game_object_transform(api, object) else {
            return Vec::new();
        };
        let Some(get_object) = self.comp_get_game_object else {
            return vec![object];
        };
        let mut objects = Vec::new();
        for _ in 0..64 {
            if transform == root {
                return objects;
            }
            let object = unsafe { api.invoke(get_object, transform, &mut []) };
            if !object.is_null() {
                objects.push(object);
            }
            let Some(parent) = self.transform_parent(api, transform) else {
                break;
            };
            transform = parent;
        }
        vec![object]
    }

    pub fn transform_local_rotation(&self, api: &Il2CppApi, object: Object) -> Option<Quat> {
        let result = unsafe { api.invoke(self.transform_get_local_rot?, object, &mut []) };
        unsafe { api.unbox::<Quat>(result) }
    }

    pub fn transform_local_position(&self, api: &Il2CppApi, object: Object) -> Option<Vec3> {
        let result = unsafe { api.invoke(self.transform_get_local_pos?, object, &mut []) };
        unsafe { api.unbox::<Vec3>(result) }
    }

    pub fn set_transform_position(&self, api: &Il2CppApi, object: Object, mut position: Vec3) {
        if let Some(method) = self.transform_set_position {
            unsafe { api.invoke(method, object, &mut [(&mut position as *mut Vec3).cast()]) };
        }
    }

    pub fn transform_position(&self, api: &Il2CppApi, transform: Object) -> Option<Vec3> {
        if transform.is_null() {
            return None;
        }
        let res = unsafe { api.invoke(self.transform_get_position, transform, &mut []) };
        unsafe { api.unbox::<Vec3>(res) }
    }

    pub fn component_game_object(&self, api: &Il2CppApi, component: Object) -> Option<Object> {
        if component.is_null() {
            return None;
        }
        let object = unsafe { api.invoke(self.comp_get_game_object?, component, &mut []) };
        if object.is_null() { None } else { Some(object) }
    }

    pub fn component_transform(&self, api: &Il2CppApi, component: Object) -> Option<Object> {
        if component.is_null() {
            return None;
        }
        let tr = unsafe { api.invoke(self.comp_get_transform, component, &mut []) };
        if tr.is_null() { None } else { Some(tr) }
    }

    pub fn component_position(&self, api: &Il2CppApi, component: Object) -> Option<Vec3> {
        let transform = self.component_transform(api, component)?;
        self.transform_position(api, transform)
    }

    pub fn transform_rotation(&self, api: &Il2CppApi, transform: Object) -> Option<Quat> {
        if transform.is_null() {
            return None;
        }
        let method = self.transform_get_rotation?;
        let res = unsafe { api.invoke(method, transform, &mut []) };
        unsafe { api.unbox::<Quat>(res) }
    }

    pub fn set_transform_rotation(&self, api: &Il2CppApi, transform: Object, mut rot: Quat) {
        if transform.is_null() {
            return;
        }
        let Some(method) = self.transform_set_rotation else {
            return;
        };
        let mut args: [*mut c_void; 1] = [(&mut rot as *mut Quat).cast()];
        unsafe { api.invoke(method, transform, &mut args) };
    }

    pub fn set_transform_local_position(&self, api: &Il2CppApi, transform: Object, mut pos: Vec3) {
        if transform.is_null() {
            return;
        }
        let Some(method) = self.transform_set_local_pos else {
            return;
        };
        let mut args: [*mut c_void; 1] = [(&mut pos as *mut Vec3).cast()];
        unsafe { api.invoke(method, transform, &mut args) };
    }

    pub fn set_transform_local_rotation(&self, api: &Il2CppApi, transform: Object, mut rot: Quat) {
        if transform.is_null() {
            return;
        }
        let Some(method) = self.transform_set_local_rot else {
            return;
        };
        let mut args: [*mut c_void; 1] = [(&mut rot as *mut Quat).cast()];
        unsafe { api.invoke(method, transform, &mut args) };
    }

    pub fn set_game_object_active(&self, api: &Il2CppApi, go: Object, mut active: bool) {
        if go.is_null() {
            return;
        }
        let Some(method) = self.game_object_set_active else {
            return;
        };
        let mut args: [*mut c_void; 1] = [(&mut active as *mut bool).cast()];
        unsafe { api.invoke(method, go, &mut args) };
    }

    pub fn game_object_transform(&self, api: &Il2CppApi, go: Object) -> Option<Object> {
        if go.is_null() {
            return None;
        }
        let method = self.game_object_get_transform?;
        let tr = unsafe { api.invoke(method, go, &mut []) };
        if tr.is_null() { None } else { Some(tr) }
    }
}
