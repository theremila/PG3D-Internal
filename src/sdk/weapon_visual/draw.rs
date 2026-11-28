use super::{DrawContext, VisualResources, WeaponVisualSdk};
use crate::il2cpp::{Il2CppApi, Object};
use crate::unity::Mat4;
use std::ptr;

impl WeaponVisualSdk {
    /// One retained baked mesh per skinned renderer, bounded to the equipped weapon.
    pub fn draw(
        &self,
        api: &Il2CppApi,
        renderer: Object,
        transform: Object,
        context: &DrawContext,
        resources: &mut VisualResources,
    ) -> bool {
        let DrawContext {
            mapping,
            camera,
            probe_anchor,
        } = *context;
        let effect = self
            .effect_bakers
            .iter()
            .find_map(|(ty, bake, is_particle)| {
                (self.component(api, renderer, *ty) == Some(renderer))
                    .then_some((*bake, *is_particle))
            });
        let Some(mesh) = self.source_mesh(api, renderer, camera, effect, resources) else {
            return false;
        };
        let Some(matrix) = self.matrix(api, transform, false) else {
            return false;
        };
        let mut matrix = mapping.multiply(matrix);
        if matrix.0.iter().any(|v| !v.is_finite()) {
            return false;
        }
        let materials = unsafe { api.invoke(self.materials, renderer, &mut []) };
        if materials.is_null() {
            return false;
        }
        let count = unsafe { api.invoke(self.submesh_count, mesh, &mut []) };
        let Some(count) = (unsafe { api.unbox::<i32>(count) }) else {
            return false;
        };
        let count = (count.max(0) as usize)
            .min(api.array_len(materials))
            .min(64);
        let Some(block) = self.source_properties(api, renderer, resources) else {
            return false;
        };
        let mut drawn = false;
        for index in 0..count {
            let material = unsafe { api.array_get_obj(materials, index) };
            if material.is_null() {
                continue;
            }
            crate::core::diagnostics::record(
                crate::core::diagnostics::DiagChannel::WeaponVisual,
                || {
                    let shader = unsafe { api.invoke(self.get_shader, material, &mut []) };
                    let name = if shader.is_null() {
                        None
                    } else {
                        let value = unsafe { api.invoke(self.get_name, shader, &mut []) };
                        unsafe { api.read_string(value) }
                    };
                    format!(
                        "visual shader={name:?} light_probes=BlendProbes property_block=true effect={} materials={count}",
                        effect.is_some()
                    )
                },
            );
            let mut layer: i32 = 0;
            let mut submesh = index as i32;
            let mut shadows: i32 = 1;
            let mut receive_shadows = true;
            // The full body uses scene lighting; Off left the copied lit skin
            // without its indirect light contribution.
            let mut probes: i32 = 1;
            // Exact Graphics.DrawMesh(Mesh, Matrix4x4, Material, int, Camera,
            // int, MaterialPropertyBlock, ShadowCastingMode, bool, Transform,
            // LightProbeUsage, LightProbeProxyVolume) from the installed metadata.
            drawn |= unsafe {
                api.invoke_checked(
                    self.draw_mesh,
                    ptr::null_mut(),
                    &mut [
                        mesh,
                        (&mut matrix as *mut Mat4).cast(),
                        material,
                        (&mut layer as *mut i32).cast(),
                        camera,
                        (&mut submesh as *mut i32).cast(),
                        block,
                        (&mut shadows as *mut i32).cast(),
                        (&mut receive_shadows as *mut bool).cast(),
                        probe_anchor,
                        (&mut probes as *mut i32).cast(),
                        ptr::null_mut(),
                    ],
                )
            };
        }
        drawn
    }
}
