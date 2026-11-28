use std::ffi::c_void;

use crate::il2cpp::{Domain, Il2CppApi, Image, Method};

pub struct UnitySdk {
    comp_get_transform: Method,
    comp_get_game_object: Option<Method>,
    game_object_get_layer: Option<Method>,
    game_object_set_active: Option<Method>,
    game_object_get_transform: Option<Method>,
    transform_get_position: Method,
    transform_get_rotation: Option<Method>,
    transform_set_rotation: Option<Method>,
    transform_set_local_pos: Option<Method>,
    transform_set_local_rot: Option<Method>,
    screen_get_height: Method,
    text_mesh_get_text: Option<Method>,
    physics_linecast: Option<Method>,
    character_is_grounded: Option<Method>,
    pub character_move_ptr: Option<*mut c_void>,
    animator_enabled: Option<Method>,
    animator_set_enabled: Option<Method>,
    animator_culling: Option<Method>,
    animator_set_culling: Option<Method>,
    animator_update: Option<Method>,
    animator_set_float: Option<Method>,
    animator_set_bool: Option<Method>,
    shared_materials: Option<Method>,
    main_texture: Option<Method>,
    renderer_type: Option<usize>,
    get_components: Option<Method>,
    renderer_enabled: Option<Method>,
    renderer_set_enabled: Option<Method>,
    renderer_shadow: Option<Method>,
    renderer_set_shadow: Option<Method>,
    game_object_active: Option<Method>,
    game_object_active_hierarchy: Option<Method>,
    transform_get_local_pos: Option<Method>,
    transform_get_local_rot: Option<Method>,
    transform_get_parent: Option<Method>,
    transform_set_position: Option<Method>,
    delta_time: Option<Method>,
    frame_count: Option<Method>,
    pub raycast_ptr: Option<*mut c_void>,
    pub raycast_all_ptr: Option<*mut c_void>,
    pub raycast_non_alloc_ptr: Option<*mut c_void>,
}

mod animation;
mod physics;
mod rendering;
mod scene;

// Resolved metadata is immutable. Engine invocations remain on the game thread.
unsafe impl Send for UnitySdk {}
unsafe impl Sync for UnitySdk {}

impl UnitySdk {
    pub fn resolve(api: &Il2CppApi, domain: Domain, core_image: Image) -> Option<Self> {
        let component_cls = api.class_from_name(core_image, "UnityEngine", "Component")?;
        let transform_cls = api.class_from_name(core_image, "UnityEngine", "Transform")?;
        let screen_cls = api.class_from_name(core_image, "UnityEngine", "Screen")?;

        let comp_get_transform = api.method_from_name(component_cls, "get_transform", 0)?;
        let comp_get_game_object = api.method_from_name(component_cls, "get_gameObject", 0);
        let game_object_cls = api.class_from_name(core_image, "UnityEngine", "GameObject");
        let game_object_get_layer =
            game_object_cls.and_then(|cls| api.method_from_name(cls, "get_layer", 0));
        let game_object_set_active =
            game_object_cls.and_then(|cls| api.method_from_name(cls, "SetActive", 1));
        let game_object_get_transform =
            game_object_cls.and_then(|cls| api.method_from_name(cls, "get_transform", 0));
        let transform_get_position = api.method_from_name(transform_cls, "get_position", 0)?;
        let transform_get_rotation = api.method_from_name(transform_cls, "get_rotation", 0);
        let transform_set_rotation = api.method_from_name(transform_cls, "set_rotation", 1);
        let transform_set_local_pos = api.method_from_name(transform_cls, "set_localPosition", 1);
        let transform_set_local_rot = api.method_from_name(transform_cls, "set_localRotation", 1);
        let screen_get_height = api.method_from_name(screen_cls, "get_height", 0)?;

        let text_mesh_get_text = api
            .find_image(domain, "UnityEngine.TextRenderingModule")
            .and_then(|img| api.class_from_name(img, "UnityEngine", "TextMesh"))
            .and_then(|cls| api.method_from_name(cls, "get_text", 0));

        let physics_image = api.find_image(domain, "UnityEngine.PhysicsModule");
        let physics_cls =
            physics_image.and_then(|img| api.class_from_name(img, "UnityEngine", "Physics"));
        let character_cls = physics_image
            .and_then(|img| api.class_from_name(img, "UnityEngine", "CharacterController"));
        let character_is_grounded =
            character_cls.and_then(|cls| api.method_from_name(cls, "get_isGrounded", 0));
        let character_move_ptr = character_cls
            .and_then(|cls| api.method_from_name(cls, "Move", 1))
            .and_then(|m| api.method_pointer(m));
        let physics_scene_cls =
            physics_image.and_then(|img| api.class_from_name(img, "UnityEngine", "PhysicsScene"));

        let physics_linecast = physics_cls.and_then(|cls| api.method_from_name(cls, "Linecast", 4));
        let raycast_ptr = physics_scene_cls
            .and_then(|cls| api.method_from_name(cls, "Internal_Raycast_Injected", 6))
            .and_then(|m| api.method_pointer(m));
        let raycast_all_ptr = physics_cls
            .and_then(|cls| api.method_from_name(cls, "Internal_RaycastAll_Injected", 6))
            .and_then(|m| api.method_pointer(m));
        let raycast_non_alloc_ptr = physics_scene_cls
            .and_then(|cls| api.method_from_name(cls, "Internal_RaycastNonAlloc_Injected", 6))
            .and_then(|m| api.method_pointer(m));

        let renderer_cls = api.class_from_name(core_image, "UnityEngine", "Renderer");
        let renderer_type = renderer_cls
            .and_then(|cls| api.reflection_type(cls))
            .map(|obj| obj as usize);
        let get_components =
            game_object_cls.and_then(|cls| api.method_from_name(cls, "GetComponentsInternal", 6));
        let renderer_enabled =
            renderer_cls.and_then(|cls| api.method_from_name(cls, "get_enabled", 0));
        let renderer_set_enabled =
            renderer_cls.and_then(|cls| api.method_from_name(cls, "set_enabled", 1));
        let renderer_shadow =
            renderer_cls.and_then(|cls| api.method_from_name(cls, "get_shadowCastingMode", 0));
        let renderer_set_shadow =
            renderer_cls.and_then(|cls| api.method_from_name(cls, "set_shadowCastingMode", 1));
        let game_object_active =
            game_object_cls.and_then(|cls| api.method_from_name(cls, "get_activeSelf", 0));
        let transform_get_local_pos = api.method_from_name(transform_cls, "get_localPosition", 0);
        let transform_set_position = api.method_from_name(transform_cls, "set_position", 1);
        let time_cls = api.class_from_name(core_image, "UnityEngine", "Time");
        let delta_time = time_cls.and_then(|cls| api.method_from_name(cls, "get_deltaTime", 0));
        let frame_count = time_cls.and_then(|cls| api.method_from_name(cls, "get_frameCount", 0));

        let animator_cls = api
            .find_image(domain, "UnityEngine.AnimationModule")
            .and_then(|image| api.class_from_name(image, "UnityEngine", "Animator"));
        let behaviour_cls = api.class_from_name(core_image, "UnityEngine", "Behaviour");
        Some(Self {
            animator_enabled: behaviour_cls
                .and_then(|cls| api.method_from_name(cls, "get_enabled", 0)),
            animator_set_enabled: behaviour_cls
                .and_then(|cls| api.method_from_name(cls, "set_enabled", 1)),
            animator_culling: animator_cls
                .and_then(|cls| api.method_from_name(cls, "get_cullingMode", 0)),
            animator_set_culling: animator_cls
                .and_then(|cls| api.method_from_name(cls, "set_cullingMode", 1)),
            animator_update: animator_cls.and_then(|cls| api.method_from_name(cls, "Update", 1)),
            animator_set_float: animator_cls
                .and_then(|cls| api.method_from_name(cls, "SetFloatID", 2)),
            animator_set_bool: animator_cls
                .and_then(|cls| api.method_from_name(cls, "SetBoolID", 2)),
            shared_materials: renderer_cls
                .and_then(|class| api.method_from_name(class, "get_sharedMaterials", 0)),
            main_texture: api
                .class_from_name(core_image, "UnityEngine", "Material")
                .and_then(|class| api.method_from_name(class, "get_mainTexture", 0)),
            renderer_type,
            get_components,
            renderer_enabled,
            renderer_set_enabled,
            renderer_shadow,
            renderer_set_shadow,
            game_object_active,
            game_object_active_hierarchy: game_object_cls
                .and_then(|cls| api.method_from_name(cls, "get_activeInHierarchy", 0)),
            transform_get_local_pos,
            transform_get_parent: api.method_from_name(transform_cls, "get_parent", 0),
            transform_get_local_rot: api.method_from_name(transform_cls, "get_localRotation", 0),
            transform_set_position,
            delta_time,
            frame_count,
            comp_get_transform,
            comp_get_game_object,
            game_object_get_layer,
            game_object_set_active,
            game_object_get_transform,
            transform_get_position,
            transform_get_rotation,
            transform_set_rotation,
            transform_set_local_pos,
            transform_set_local_rot,
            screen_get_height,
            text_mesh_get_text,
            physics_linecast,
            character_is_grounded,
            character_move_ptr,
            raycast_ptr,
            raycast_all_ptr,
            raycast_non_alloc_ptr,
        })
    }
}
