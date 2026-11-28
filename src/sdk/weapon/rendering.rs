use super::WeaponSdk;
use crate::il2cpp::Il2CppApi;
use crate::il2cpp::Object;

impl WeaponSdk {
    pub fn renderers(&self, api: &Il2CppApi, weapon: Object) -> Vec<Object> {
        let Some(method) = self.all_renderers else {
            return Vec::new();
        };
        let array = unsafe { api.invoke(method, weapon, &mut []) };
        (0..api.array_len(array).min(256))
            .map(|index| unsafe { api.array_get_obj(array, index) })
            .filter(|object| !object.is_null())
            .collect()
    }
}
