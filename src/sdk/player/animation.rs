use super::PlayerSdk;
use crate::il2cpp::Il2CppApi;
use crate::il2cpp::Object;
use crate::memory;
use crate::sdk::unity::UnitySdk;
use crate::unity::Vec3;

impl PlayerSdk {
    pub fn update_model_motion(
        &self,
        api: &Il2CppApi,
        unity: &UnitySdk,
        player: Object,
        velocity: Vec3,
    ) {
        let Some(wrapper) = self.skin_component(player, self.player_animation_off) else {
            return;
        };
        let Some(offset) = self.player_animator_off else {
            return;
        };
        let animator = unsafe { memory::read::<usize>(wrapper as usize + offset) } as Object;
        if animator.is_null() {
            return;
        }
        let Some(transform) = unity.component_transform(api, player) else {
            return;
        };
        let Some(rotation) = unity.transform_rotation(api, transform) else {
            return;
        };
        let forward = Vec3 {
            y: 0.0,
            ..rotation.forward()
        }
        .normalize()
        .unwrap_or_default();
        let right = Vec3 {
            x: forward.z,
            y: 0.0,
            z: -forward.x,
        };
        let speed = velocity.x.hypot(velocity.z);
        let scale = speed.max(1.0);
        let values = [
            0.0,
            (velocity.x * right.x + velocity.z * right.z) / scale,
            (velocity.x * forward.x + velocity.z * forward.z) / scale,
            speed,
        ];
        for (index, offset) in self.motion_hash_offsets.iter().enumerate() {
            let Some(offset) = offset else { continue };
            let id = unsafe { memory::read::<i32>(wrapper as usize + offset) };
            if index == 0 {
                if let Some(character) = self.character(player)
                    && let Some(grounded) = unity.character_grounded(api, character)
                {
                    unity.set_animator_bool(api, animator, id, grounded);
                }
            } else {
                unity.set_animator_float(api, animator, id, values[index]);
            }
        }
    }

    pub fn update_third_person_animation(&self, api: &Il2CppApi, player: Object, mut speed: f32) {
        let (Some(animation), Some(method)) = (
            self.skin_component(player, self.third_animation_off),
            self.third_animation_speed,
        ) else {
            return;
        };
        if !speed.is_finite() {
            return;
        }
        speed = speed.clamp(0.0, 40.0);
        unsafe { api.invoke(method, animation, &mut [(&mut speed as *mut f32).cast()]) };
    }
}
