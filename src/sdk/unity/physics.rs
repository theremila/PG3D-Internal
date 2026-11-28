use super::UnitySdk;
use crate::il2cpp::Il2CppApi;
use crate::il2cpp::Object;
use crate::unity::Vec3;
use std::ffi::c_void;
use std::ptr;

const QUERY_TRIGGER_IGNORE: i32 = 1;

impl UnitySdk {
    pub fn character_grounded(&self, api: &Il2CppApi, character: Object) -> Option<bool> {
        let result = unsafe { api.invoke(self.character_is_grounded?, character, &mut []) };
        unsafe { api.unbox::<bool>(result) }
    }

    pub fn is_visible(
        &self,
        api: &Il2CppApi,
        from: Vec3,
        to: Vec3,
        ignore_layer: Option<i32>,
    ) -> bool {
        let Some(linecast) = self.physics_linecast else {
            return true;
        };
        let dist = from.distance(to);
        if dist <= 1.1 {
            return true;
        }

        // Pull endpoints slightly inward so local & target player colliders are not hit.
        let mut start = from.lerp(to, 0.35 / dist);
        let mut end = from.lerp(to, (dist - 0.55) / dist);

        // Exclude IgnoreRaycast (2), UI (5), and the target player's own layer.
        let mut mask: i32 = !((1 << 2) | (1 << 5));
        if let Some(layer) = ignore_layer
            && (0..32).contains(&layer)
        {
            mask &= !(1 << layer);
        }
        let mut trigger_mode = QUERY_TRIGGER_IGNORE;

        let mut args: [*mut c_void; 4] = [
            (&mut start as *mut Vec3).cast(),
            (&mut end as *mut Vec3).cast(),
            (&mut mask as *mut i32).cast(),
            (&mut trigger_mode as *mut i32).cast(),
        ];
        let res = unsafe { api.invoke(linecast, ptr::null_mut(), &mut args) };
        let hit = unsafe { api.unbox::<bool>(res) }.unwrap_or(false);
        !hit
    }
}
