use super::ThirdPerson;
use crate::il2cpp::{Il2CppApi, Object};
use crate::sdk::Pg3dSdk;

impl ThirdPerson {
    pub fn restore_pose(&mut self, api: &Il2CppApi, sdk: &Pg3dSdk, player: Object) {
        if let Some((id, rotation)) = self.body_rotation.take()
            && sdk
                .player
                .model_pose_bones(player)
                .0
                .is_some_and(|bone| bone as usize == id)
        {
            sdk.unity
                .set_transform_local_rotation(api, id as Object, rotation);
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
        let Some((_, yaw)) = angles else {
            self.restore_pose(api, sdk, player);
            return;
        };
        let Some(root) = sdk.player.model_pose_bones(player).0 else {
            return;
        };
        if !yaw.is_finite() || sdk.unity.transform_is_ancestor(api, root, camera) {
            return;
        }
        let (Some(world), Some(local)) = (
            sdk.unity.transform_rotation(api, root),
            sdk.unity.transform_local_rotation(api, root),
        ) else {
            return;
        };
        self.body_rotation = Some((root as usize, local));
        sdk.unity.set_transform_rotation(
            api,
            root,
            crate::unity::Quat::from_euler_deg(0.0, yaw).compose(world),
        );
    }
}
