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
            if scene.body_renderers.is_empty() {
                break;
            }
            let object = renderer as Object;
            if let Some((enabled, shadow)) = sdk.unity.renderer_state(api, object) {
                self.renderers
                    .entry(renderer)
                    .and_modify(|state| {
                        // Effects can enable their renderer only when firing.
                        // Observe those native transitions even after first capture.
                        if enabled && scene.weapon_renderers.contains(&object) {
                            state.0 = true;
                        }
                    })
                    .or_insert((enabled, shadow));
                let is_body = scene.body_renderers.contains(&renderer);
                let is_weapon = scene
                    .weapon_renderers
                    .iter()
                    .any(|r| *r as usize == renderer)
                    && !scene.weapon_arms.iter().any(|r| *r as usize == renderer);
                let original_enabled = self.renderers.get(&renderer).map_or(enabled, |s| s.0);
                let is_running_arms = sdk.player.model_arms_renderer(player) == Some(object);
                let visible = (is_body && !(is_running_arms && self.replace_arms))
                    || (is_weapon && !self.hidden_weapon.contains(&renderer) && original_enabled);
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
        self.last_position = None;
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
