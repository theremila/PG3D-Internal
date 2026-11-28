use super::PlayerSdk;
use crate::il2cpp::Il2CppApi;
use crate::il2cpp::Object;
use crate::memory;
use crate::sdk::unity::UnitySdk;

impl PlayerSdk {
    pub(super) fn skin_component(&self, player: Object, offset: Option<usize>) -> Option<Object> {
        let skin = unsafe { memory::read::<usize>(player as usize + self.skin_name_off?) };
        if skin == 0 {
            return None;
        }
        let object = unsafe { memory::read::<usize>(skin + offset?) } as Object;
        if object.is_null() { None } else { Some(object) }
    }

    pub fn skin_transform(
        &self,
        api: &Il2CppApi,
        unity: &UnitySdk,
        player: Object,
    ) -> Option<Object> {
        let skin =
            unsafe { memory::read::<usize>(player as usize + self.skin_name_off?) } as Object;
        unity.component_transform(api, skin)
    }

    pub fn fps_arms(&self, player: Object) -> Option<Object> {
        self.skin_component(player, self.skin_arms_off)
    }

    pub fn control(&self, player: Object) -> Option<Object> {
        self.skin_component(player, self.control_off)
    }

    pub fn character(&self, player: Object) -> Option<Object> {
        self.skin_component(player, self.character_off)
    }

    pub fn local_skin_player(&self, skin: Object) -> Option<Object> {
        if skin.is_null()
            || !unsafe { memory::read::<bool>(skin as usize + self.skin_is_mine_off?) }
        {
            return None;
        }
        let player =
            unsafe { memory::read::<usize>(skin as usize + self.skin_player_off?) } as Object;
        if player.is_null() { None } else { Some(player) }
    }

    pub fn is_player_animation(&self, animation: Object, player: Object) -> bool {
        self.skin_component(player, self.player_animation_off) == Some(animation)
    }

    pub fn model_pose_bones(&self, player: Object) -> (Option<Object>, Option<Object>) {
        let read = |offset: Option<usize>| {
            let wrapper = self.skin_component(player, self.player_animation_off)?;
            let bone = unsafe { memory::read::<usize>(wrapper as usize + offset?) } as Object;
            if bone.is_null() { None } else { Some(bone) }
        };
        (read(self.model_root_off), read(self.model_head_off))
    }

    pub fn weapon_points(&self, player: Object) -> Option<(Object, Object)> {
        let wrapper = self.skin_component(player, self.player_animation_off)?;
        let read = |off: Option<usize>| {
            let p = unsafe { memory::read::<usize>(wrapper as usize + off?) } as Object;
            if p.is_null() { None } else { Some(p) }
        };
        Some((
            read(self.weapon_points_off[0])?,
            read(self.weapon_points_off[1])?,
        ))
    }

    /// Native PlayerAnimationWrapper reparents this entire rig to
    /// weaponPointNotMine for remote players, with localPosition = zero.
    pub fn held_weapon_points(
        &self,
        api: &Il2CppApi,
        unity: &UnitySdk,
        player: Object,
    ) -> Option<(Object, Object)> {
        let control = self.control(player)?;
        let rig = unsafe { memory::read::<usize>(control as usize + self.held_rig_off?) } as Object;
        if rig.is_null() {
            return None;
        }
        let source = unity.game_object_transform(api, rig)?;
        let world = self.weapon_points(player)?.1;
        Some((source, world))
    }

    pub fn model_animators(&self, player: Object) -> Vec<Object> {
        [
            (self.player_animation_off, self.player_animator_off),
            (self.third_animation_off, self.third_animator_off),
        ]
        .into_iter()
        .filter_map(|(wrapper_off, animator_off)| {
            let wrapper = self.skin_component(player, wrapper_off)?;
            let animator =
                unsafe { memory::read::<usize>(wrapper as usize + animator_off?) } as Object;
            if animator.is_null() {
                None
            } else {
                Some(animator)
            }
        })
        .collect()
    }

    pub fn model_arms_renderer(&self, player: Object) -> Option<Object> {
        let offset = self.model_renderer_offsets[2]?;
        let renderer = unsafe { memory::read::<usize>(player as usize + offset) } as Object;
        if renderer.is_null() {
            None
        } else {
            Some(renderer)
        }
    }

    pub fn model_renderers(&self, player: Object) -> Vec<Object> {
        self.model_renderer_offsets
            .iter()
            .flatten()
            .map(|offset| unsafe { memory::read::<usize>(player as usize + offset) } as Object)
            .filter(|renderer| !renderer.is_null())
            .collect()
    }

    pub fn fps_renderer(&self, player: Object) -> Option<Object> {
        let renderer =
            unsafe { memory::read::<usize>(player as usize + self.fps_renderer_off?) } as Object;
        if renderer.is_null() {
            None
        } else {
            Some(renderer)
        }
    }

    pub fn third_person_renderers(&self, api: &Il2CppApi, player: Object) -> Vec<Object> {
        let (Some(animation), Some(offset)) = (
            self.skin_component(player, self.third_animation_off),
            self.third_renderers_off,
        ) else {
            return Vec::new();
        };
        let array = unsafe { memory::read::<usize>(animation as usize + offset) } as Object;
        (0..api.array_len(array).min(256))
            .map(|i| unsafe { api.array_get_obj(array, i) })
            .filter(|renderer| !renderer.is_null())
            .collect()
    }

    pub fn skin_objects(&self, player: Object) -> Option<(Object, Object, Object)> {
        let skin = unsafe { memory::read::<usize>(player as usize + self.skin_name_off?) };
        if skin == 0 {
            return None;
        }
        let read_obj = |off: Option<usize>| -> Object {
            off.map(|o| unsafe { memory::read::<usize>(skin + o) } as Object)
                .unwrap_or(std::ptr::null_mut())
        };
        Some((
            read_obj(self.skin_fps_obj_off),
            read_obj(self.skin_body_layer_off),
            read_obj(self.skin_head_obj_off),
        ))
    }
}
