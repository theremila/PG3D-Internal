use super::ThirdPerson;
use super::scene::Scene;
use crate::il2cpp::{Il2CppApi, Object};
use crate::sdk::Pg3dSdk;

impl ThirdPerson {
    pub(super) fn record_model(
        &self,
        api: &Il2CppApi,
        sdk: &Pg3dSdk,
        player: Object,
        transform: Object,
        scene: &Scene,
    ) {
        crate::core::diagnostics::record(
            crate::core::diagnostics::DiagChannel::ThirdPerson,
            || {
                format!(
                    "model body_renderers={} fps_alias={} animators={:?} head_bone={} head_camera_parent={} hidden_weapon_arms={} root_camera_parent={} weapon_visual={} world_weapon_drawn={} held_arms_drawn={} replace_arms={}",
                    scene.body_renderers.len(),
                    sdk.player
                        .fps_renderer(player)
                        .is_some_and(|object| scene.body_renderers.contains(&(object as usize))),
                    sdk.player
                        .model_animators(player)
                        .iter()
                        .map(|object| sdk.unity.animator_state(api, *object))
                        .collect::<Vec<_>>(),
                    sdk.player.model_pose_bones(player).1.is_some(),
                    sdk.player
                        .model_pose_bones(player)
                        .1
                        .is_some_and(|head| sdk.unity.transform_is_ancestor(api, head, transform)),
                    scene.weapon_arms.len(),
                    sdk.player
                        .model_pose_bones(player)
                        .0
                        .is_some_and(|root| sdk.unity.transform_is_ancestor(api, root, transform)),
                    sdk.weapon_visual.is_some(),
                    self.weapon_drawn,
                    self.held_arms_drawn,
                    self.replace_arms
                )
            },
        );
    }
}
