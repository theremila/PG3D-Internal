use super::ThirdPerson;
use crate::il2cpp::{Il2CppApi, Object};
use crate::sdk::Pg3dSdk;

impl ThirdPerson {
    /// Remove last frame's visual offsets before the game's procedural animation runs.
    pub fn restore_pose(&mut self, api: &Il2CppApi, sdk: &Pg3dSdk, player: Object) {
        let bones = sdk.player.model_pose_bones(player);
        for (current, saved) in [
            (bones.0, &mut self.body_rotation),
            (bones.1, &mut self.head_rotation),
        ] {
            if let Some((id, rotation)) = saved.take()
                && current.is_some_and(|bone| bone as usize == id)
            {
                sdk.unity
                    .set_transform_local_rotation(api, id as Object, rotation);
            }
        }
    }

    pub(super) fn update_pose(
        &mut self,
        api: &Il2CppApi,
        sdk: &Pg3dSdk,
        player: Object,
        camera: Object,
        angles: Option<(f32, f32)>,
    ) {
        let Some((pitch, yaw)) = angles else {
            self.restore_pose(api, sdk, player);
            return;
        };
        let (root, head) = sdk.player.model_pose_bones(player);
        let Some(actor) = sdk
            .unity
            .component_transform(api, player)
            .and_then(|t| sdk.unity.transform_rotation(api, t))
        else {
            return;
        };
        // Capture both world poses BEFORE changing the ancestor. Bone bind axes are
        // not necessarily Unity's world Y/X axes.
        let root_world = root.and_then(|t| sdk.unity.transform_rotation(api, t));
        let head_world = head.and_then(|t| sdk.unity.transform_rotation(api, t));
        self.body_rotation = root.and_then(|t| {
            sdk.unity
                .transform_local_rotation(api, t)
                .map(|q| (t as usize, q))
        });
        self.head_rotation = head.and_then(|t| {
            sdk.unity
                .transform_local_rotation(api, t)
                .map(|q| (t as usize, q))
        });
        for (bone, world, head_pitch) in [(root, root_world, 0.0), (head, head_world, pitch)] {
            let (Some(bone), Some(world)) = (bone, world) else {
                continue;
            };
            if sdk.unity.transform_is_ancestor(api, bone, camera) {
                continue;
            }
            let rotation = world.visual_offset(actor, head_pitch, yaw);
            sdk.unity.set_transform_rotation(api, bone, rotation);
        }
        crate::core::diagnostics::record(crate::core::diagnostics::DiagChannel::Pose, || {
            let direction = |bone: Option<Object>| {
                bone.and_then(|t| sdk.unity.transform_rotation(api, t))
                    .map(|q| q.forward())
            };
            format!(
                "pose pitch={pitch:.1} yaw={yaw:.1} root={:?} head={:?} world_weapon_drawn={} baked_meshes={}",
                direction(root),
                direction(head),
                self.weapon_drawn,
                self.resources.mesh_count()
            )
        });
    }
}
