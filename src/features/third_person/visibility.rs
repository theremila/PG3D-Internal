use super::ThirdPerson;
use super::scene::Scene;
use crate::il2cpp::{Il2CppApi, Object};
use crate::sdk::Pg3dSdk;

impl ThirdPerson {
    pub(super) fn show_model(
        &mut self,
        api: &Il2CppApi,
        sdk: &Pg3dSdk,
        player: Object,
        camera: Object,
        scene: &Scene,
    ) -> i32 {
        for id in scene.all_renderers.iter().copied() {
            let object = id as Object;
            if let Some(state) = sdk.unity.renderer_state(api, object) {
                self.renderers
                    .entry(id)
                    .and_modify(|saved| {
                        if state.0 && scene.weapon_renderers.contains(&object) {
                            saved.0 = true;
                        }
                    })
                    .or_insert(state);
            }
        }
        for object in scene
            .active_objects
            .iter()
            .copied()
            .map(|object| object as Object)
        {
            if let Some(active) = sdk.unity.game_object_active(api, object) {
                self.objects.entry(object as usize).or_insert(active);
                if !active {
                    sdk.unity.set_game_object_active(api, object, true);
                }
            }
        }
        let mut mask = sdk.camera.mask(api, camera).unwrap_or(0);
        for renderer in scene.all_renderers.iter().copied() {
            let object = renderer as Object;
            if let Some((_, shadow)) = sdk.unity.renderer_state(api, object) {
                let is_body = scene.body_renderers.contains(&renderer);
                let is_running_arms = sdk.player.model_arms_renderer(player) == Some(object);
                let visible = is_body && !(is_running_arms && self.replace_arms);
                sdk.unity.set_renderer_state(
                    api,
                    object,
                    visible,
                    if shadow == 3 { 1 } else { shadow },
                );
                if is_body && let Some(layer @ 0..=31) = sdk.unity.component_layer(api, object) {
                    mask |= 1 << layer;
                }
            }
        }
        mask
    }

    pub(super) fn restore_scene(
        &mut self,
        api: &Il2CppApi,
        sdk: &Pg3dSdk,
        player: Object,
        camera: Object,
        transform: Object,
        scene: &Scene,
    ) {
        self.update_pose(api, sdk, player, transform, None);
        self.animation_frame = None;
        for wrapper in sdk.player.animation_wrappers(player).into_iter().flatten() {
            if let Some(enabled) = self.behaviours.remove(&(wrapper as usize)) {
                sdk.unity.set_behaviour_enabled(api, wrapper, enabled);
            }
        }
        for animator in sdk.player.model_animators(player) {
            if let Some((enabled, culling)) = self.animators.remove(&(animator as usize)) {
                sdk.unity
                    .set_animator_state(api, animator, enabled, culling);
            }
        }
        for renderer in scene.all_renderers.iter().copied() {
            if let Some((enabled, shadow)) = self.renderers.remove(&renderer) {
                sdk.unity
                    .set_renderer_state(api, renderer as Object, enabled, shadow);
            }
        }
        for object in scene
            .active_objects
            .iter()
            .copied()
            .map(|object| object as Object)
        {
            if let Some(active) = self.objects.get(&(object as usize)) {
                sdk.unity.set_game_object_active(api, object, *active);
            }
        }
        if let Some(position) = self.camera_position.take() {
            sdk.unity
                .set_transform_local_position(api, transform, position);
        }
        if let Some(mask) = self.camera_mask.take() {
            sdk.camera.set_mask(api, camera, mask);
        }
        self.objects.clear();
    }
}
