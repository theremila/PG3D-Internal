use super::ThirdPerson;
use crate::il2cpp::{Il2CppApi, Object};
use crate::sdk::Pg3dSdk;

impl ThirdPerson {
    pub(super) fn update_motion(&mut self, api: &Il2CppApi, sdk: &Pg3dSdk, player: Object) {
        let Some(frame) = sdk.unity.frame_count(api) else {
            return;
        };
        if self.animation_frame == Some(frame) {
            return;
        }
        self.animation_frame = Some(frame);
        for wrapper in sdk.player.animation_wrappers(player).into_iter().flatten() {
            if let Some(enabled) = sdk.unity.behaviour_enabled(api, wrapper) {
                self.behaviours.entry(wrapper as usize).or_insert(enabled);
                if !enabled {
                    sdk.unity.set_behaviour_enabled(api, wrapper, true);
                }
            }
        }
        for animator in sdk.player.model_animators(player) {
            if let Some(state) = sdk.unity.animator_state(api, animator) {
                self.animators.entry(animator as usize).or_insert(state);
                if !state.0 || state.1 != 0 {
                    sdk.unity.set_animator_state(api, animator, true, 0);
                }
            }
        }
    }
}

pub struct AnimationView<'a> {
    api: &'a Il2CppApi,
    unity: &'a crate::sdk::unity::UnitySdk,
    transform: Object,
    rotation: crate::unity::Quat,
}

impl<'a> AnimationView<'a> {
    pub fn capture(
        api: &'a Il2CppApi,
        sdk: &'a Pg3dSdk,
        player: Object,
        angles: Option<(f32, f32)>,
    ) -> Option<Self> {
        let (pitch, _) = angles?;
        if !pitch.is_finite() {
            return None;
        }
        let camera = sdk.player.animation_camera(player)?;
        let transform = sdk.unity.component_transform(api, camera)?;
        let rotation = sdk.unity.transform_rotation(api, transform)?;
        let actor = sdk.unity.component_transform(api, player)?;
        let facing = sdk.unity.transform_rotation(api, actor)?;
        let view = Self {
            api,
            unity: &sdk.unity,
            transform,
            rotation,
        };
        sdk.unity.set_transform_rotation(
            api,
            transform,
            facing.compose(crate::unity::Quat::from_euler_deg(pitch, 0.0)),
        );
        Some(view)
    }
}

impl Drop for AnimationView<'_> {
    fn drop(&mut self) {
        self.unity
            .set_transform_rotation(self.api, self.transform, self.rotation);
    }
}
