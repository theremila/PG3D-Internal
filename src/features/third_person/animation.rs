use super::ThirdPerson;
use crate::il2cpp::{Il2CppApi, Object};
use crate::sdk::Pg3dSdk;

impl ThirdPerson {
    pub(super) fn update_motion(
        &mut self,
        api: &Il2CppApi,
        sdk: &Pg3dSdk,
        player: Object,
        after_animation: bool,
    ) {
        if after_animation
            && let Some(frame) = sdk.unity.frame_count(api)
            && self.animation_frame != Some(frame)
            && let Some(position) = sdk.unity.component_position(api, player)
        {
            self.animation_frame = Some(frame);
            for animator in sdk.player.model_animators(player) {
                if let Some(state) = sdk.unity.animator_state(api, animator) {
                    self.animators.entry(animator as usize).or_insert(state);
                    if !state.0 || state.1 != 0 {
                        sdk.unity.set_animator_state(api, animator, true, 0);
                        if let Some(dt) = sdk.unity.delta_time(api) {
                            sdk.unity.update_animator(api, animator, dt);
                        }
                    }
                }
            }
            if let (Some(previous), Some(dt)) = (self.last_position, sdk.unity.delta_time(api))
                && dt.is_finite()
                && dt > 0.0
                && dt <= 0.1
            {
                let delta = position.sub(previous);
                sdk.player
                    .update_model_motion(api, &sdk.unity, player, delta.scale(1.0 / dt));
                sdk.player
                    .update_third_person_animation(api, player, delta.x.hypot(delta.z) / dt);
            }
            self.last_position = Some(position);
        }
    }
}
