use super::PlayerSdk;
use crate::il2cpp::Object;

impl PlayerSdk {
    pub fn animation_wrappers(&self, player: Object) -> [Option<Object>; 2] {
        [
            self.skin_component(player, self.player_animation_off),
            self.skin_component(player, self.third_animation_off),
        ]
    }
    pub fn native_animation_values(
        &self,
        api: &crate::il2cpp::Il2CppApi,
        unity: &crate::sdk::unity::UnitySdk,
        player: Object,
    ) -> Option<(bool, [f32; 3])> {
        let wrapper = self.skin_component(player, self.player_animation_off)?;
        let animator =
            unsafe { crate::memory::read::<Object>(wrapper as usize + self.player_animator_off?) };
        if animator.is_null() {
            return None;
        }
        let mut ids = [0_i32; 4];
        for (id, offset) in ids.iter_mut().zip(self.animation_parameters) {
            *id = unsafe { crate::memory::read::<i32>(wrapper as usize + offset?) };
        }
        Some((
            unity.animator_bool(api, animator, ids[0])?,
            [
                unity.animator_float(api, animator, ids[1])?,
                unity.animator_float(api, animator, ids[2])?,
                unity.animator_float(api, animator, ids[3])?,
            ],
        ))
    }
}
