use super::UnitySdk;
use crate::il2cpp::{Il2CppApi, Method, Object};
use crate::unity::{Quat, Vec3};

fn invoke_unbox<T: Copy>(api: &Il2CppApi, method: Option<Method>, obj: Object) -> Option<T> {
    if obj.is_null() {
        return None;
    }
    let res = unsafe { api.invoke(method?, obj, &mut []) };
    unsafe { api.unbox::<T>(res) }
}

fn invoke_obj(api: &Il2CppApi, method: Option<Method>, obj: Object) -> Option<Object> {
    if obj.is_null() {
        return None;
    }
    let res = unsafe { api.invoke(method?, obj, &mut []) };
    (!res.is_null()).then_some(res)
}

fn invoke_set<T>(api: &Il2CppApi, method: Option<Method>, obj: Object, mut val: T) {
    if obj.is_null() {
        return;
    }
    if let Some(m) = method {
        unsafe { api.invoke(m, obj, &mut [(&mut val as *mut T).cast()]) };
    }
}

impl UnitySdk {
    pub fn game_object_active_in_hierarchy(&self, api: &Il2CppApi, object: Object) -> Option<bool> {
        invoke_unbox(api, self.game_object_active_hierarchy, object)
    }

    pub fn game_object_active(&self, api: &Il2CppApi, object: Object) -> Option<bool> {
        invoke_unbox(api, self.game_object_active, object)
    }

    pub fn transform_parent(&self, api: &Il2CppApi, transform: Object) -> Option<Object> {
        invoke_obj(api, self.transform_get_parent, transform)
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
            let go = unsafe { api.invoke(get_object, transform, &mut []) };
            if !go.is_null() {
                objects.push(go);
            }
            let Some(parent) = self.transform_parent(api, transform) else {
                break;
            };
            transform = parent;
        }
        vec![object]
    }

    pub fn transform_local_rotation(&self, api: &Il2CppApi, object: Object) -> Option<Quat> {
        invoke_unbox(api, self.transform_get_local_rot, object)
    }

    pub fn transform_local_position(&self, api: &Il2CppApi, object: Object) -> Option<Vec3> {
        invoke_unbox(api, self.transform_get_local_pos, object)
    }

    pub fn set_transform_position(&self, api: &Il2CppApi, object: Object, position: Vec3) {
        invoke_set(api, self.transform_set_position, object, position);
    }

    pub fn transform_position(&self, api: &Il2CppApi, transform: Object) -> Option<Vec3> {
        invoke_unbox(api, Some(self.transform_get_position), transform)
    }

    pub fn component_game_object(&self, api: &Il2CppApi, component: Object) -> Option<Object> {
        invoke_obj(api, self.comp_get_game_object, component)
    }

    pub fn component_transform(&self, api: &Il2CppApi, component: Object) -> Option<Object> {
        invoke_obj(api, Some(self.comp_get_transform), component)
    }

    pub fn component_position(&self, api: &Il2CppApi, component: Object) -> Option<Vec3> {
        self.transform_position(api, self.component_transform(api, component)?)
    }

    pub fn transform_rotation(&self, api: &Il2CppApi, transform: Object) -> Option<Quat> {
        invoke_unbox(api, self.transform_get_rotation, transform)
    }

    pub fn set_transform_rotation(&self, api: &Il2CppApi, transform: Object, rot: Quat) {
        invoke_set(api, self.transform_set_rotation, transform, rot);
    }

    pub fn set_transform_local_position(&self, api: &Il2CppApi, transform: Object, pos: Vec3) {
        invoke_set(api, self.transform_set_local_pos, transform, pos);
    }

    pub fn set_transform_local_rotation(&self, api: &Il2CppApi, transform: Object, rot: Quat) {
        invoke_set(api, self.transform_set_local_rot, transform, rot);
    }

    pub fn set_game_object_active(&self, api: &Il2CppApi, go: Object, active: bool) {
        invoke_set(api, self.game_object_set_active, go, active);
    }

    pub fn game_object_transform(&self, api: &Il2CppApi, go: Object) -> Option<Object> {
        invoke_obj(api, self.game_object_get_transform, go)
    }
}
