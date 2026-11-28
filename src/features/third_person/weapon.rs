use super::ThirdPerson;
use super::scene::Scene;
use crate::il2cpp::{Il2CppApi, Object};
use crate::sdk::Pg3dSdk;

impl ThirdPerson {
    pub(super) fn draw_weapon(
        &mut self,
        api: &Il2CppApi,
        sdk: &Pg3dSdk,
        player: Object,
        camera: Object,
        scene: &Scene,
    ) {
        if let Some(frame) = sdk.unity.frame_count(api)
            && self.weapon_frame != Some(frame)
        {
            self.weapon_frame = Some(frame);
            self.weapon_drawn = 0;
            self.held_arms_drawn = 0;
            self.replace_arms = false;
            if let (Some(visual), Some((fps_point, world_point))) = (
                &sdk.weapon_visual,
                sdk.player.held_weapon_points(api, &sdk.unity, player),
            ) && let Some(mapping) = visual.socket_mapping(api, fps_point, world_point)
            {
                let context = crate::sdk::weapon_visual::DrawContext {
                    mapping,
                    camera,
                    probe_anchor: world_point,
                };
                for renderer in scene.weapon_renderers.iter().copied() {
                    if scene.body_renderers.contains(&(renderer as usize)) {
                        continue;
                    }
                    let Some((enabled, shadow)) = self.renderers.get(&(renderer as usize)).copied()
                    else {
                        continue;
                    };
                    if !enabled
                        || !sdk
                            .unity
                            .component_game_object(api, renderer)
                            .and_then(|go| sdk.unity.game_object_active_in_hierarchy(api, go))
                            .unwrap_or(false)
                    {
                        continue;
                    }
                    let drawn = sdk
                        .unity
                        .component_transform(api, renderer)
                        .is_some_and(|t| {
                            visual.draw(api, renderer, t, &context, &mut self.resources)
                        });
                    sdk.unity.set_renderer_state(
                        api,
                        renderer,
                        !drawn && !scene.weapon_arms.contains(&renderer),
                        shadow,
                    );
                    if drawn {
                        self.hidden_weapon.insert(renderer as usize);
                    } else {
                        self.hidden_weapon.remove(&(renderer as usize));
                    }
                    if scene.weapon_arms.contains(&renderer) {
                        self.held_arms_drawn += usize::from(drawn);
                    } else {
                        self.weapon_drawn += usize::from(drawn);
                    }
                }
            }
            self.replace_arms = crate::features::view_model::use_held_arms(
                scene.weapon_arms.len(),
                self.held_arms_drawn,
                self.weapon_drawn,
            );
            if let Some(renderer) = sdk.player.model_arms_renderer(player)
                && let Some((_, shadow)) = self.renderers.get(&(renderer as usize))
            {
                sdk.unity.set_renderer_state(
                    api,
                    renderer,
                    !self.replace_arms,
                    if *shadow == 3 { 1 } else { *shadow },
                );
            }
        }
    }
}
