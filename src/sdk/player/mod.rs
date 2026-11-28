use std::ffi::c_void;

use crate::il2cpp::{Il2CppApi, Image, Method};

pub struct PlayerSdk {
    pub update_ptr: *mut c_void,

    gui_class: Option<usize>,
    fire_button_type: Option<usize>,
    right_fire_button_off: Option<usize>,
    get_component: Option<Method>,
    set_fire_pressed: Option<Method>,
    can_fire_press: Option<Method>,
    motion_hash_offsets: [Option<usize>; 4],
    model_renderer_offsets: [Option<usize>; 4],
    fps_renderer_off: Option<usize>,
    skin_name_off: Option<usize>,
    nick_label_off: Option<usize>,
    head_transform_off: Option<usize>,
    cam_rot_broadcast_off: Option<usize>,
    weapon_sounds_off: Option<usize>,
    damageable_off: Option<usize>,
    health_bar_off: Option<usize>,

    control_off: Option<usize>,
    character_off: Option<usize>,
    camera_off: Option<usize>,
    pub skin_late_update_ptr: Option<*mut c_void>,
    pub animation_late_ptr: Option<*mut c_void>,
    skin_player_off: Option<usize>,
    player_animation_off: Option<usize>,
    model_head_off: Option<usize>,
    model_root_off: Option<usize>,
    weapon_points_off: [Option<usize>; 2],
    held_rig_off: Option<usize>,
    equipped_weapon: Option<Method>,
    player_animator_off: Option<usize>,
    third_animation_off: Option<usize>,
    third_animation_speed: Option<Method>,
    third_renderers_off: Option<usize>,
    third_animator_off: Option<usize>,
    rotate_view: Option<Method>,
    pitch_view: Option<Method>,

    skin_is_mine_off: Option<usize>,
    skin_fps_obj_off: Option<usize>,
    skin_arms_off: Option<usize>,
    skin_body_layer_off: Option<usize>,
    skin_head_obj_off: Option<usize>,

    damageable_is_dead: Option<Method>,
    damageable_is_enemy_to: Option<Method>,
    damageable_get_max_health: Option<Method>,
}

mod animation;
mod entity;
mod input;
mod model;

// Resolved metadata is immutable. Engine invocations remain on the game thread.
unsafe impl Send for PlayerSdk {}
unsafe impl Sync for PlayerSdk {}

impl PlayerSdk {
    pub fn resolve(api: &Il2CppApi, game_image: Image) -> Option<Self> {
        let player_cls = api.class_from_name(game_image, "", "Player_move_c")?;
        let update_method = api.method_from_name(player_cls, "Update", 0)?;
        let update_ptr = api.method_pointer(update_method)?;

        let skin_name_off = api.field_offset(player_cls, "mySkinName");
        let nick_label_off = api.field_offset(player_cls, "nickLabel");
        let head_transform_off = api
            .field_offset(player_cls, "PlayerHeadTransform")
            .or_else(|| api.field_offset(player_cls, "headColliderPivot"));
        let cam_rot_broadcast_off = api.field_offset(player_cls, "cameraRotationBroadcast");
        let weapon_sounds_off = api.field_offset_by_type(player_cls, "WeaponSounds");
        let health_bar_off = api.field_offset(player_cls, "HealthBarByMeshRendererPlayerBody");
        let damageable_off = api.field_offset_by_type(player_cls, "PlayerDamageable");

        let skin_cls = api.class_from_name(game_image, "", "SkinName");
        let gui_class = api.class_from_name(game_image, "", "InGameGUI");
        let button_class = api.class_from_name(game_image, "", "FireTouchButton");
        let core = api.find_image(api.domain_get(), "UnityEngine.CoreModule");
        let game_object_class =
            core.and_then(|image| api.class_from_name(image, "UnityEngine", "GameObject"));
        let skin_is_mine_off = skin_cls.and_then(|cls| api.field_offset(cls, "isMine"));
        let skin_fps_obj_off = skin_cls.and_then(|cls| api.field_offset(cls, "FPSplayerObject"));
        let skin_body_layer_off = skin_cls.and_then(|cls| api.field_offset(cls, "bodyLayer"));
        let skin_head_obj_off = skin_cls.and_then(|cls| api.field_offset(cls, "headObj"));

        let control_off = skin_cls.and_then(|cls| api.field_offset(cls, "firstPersonControl"));
        let character_off = skin_cls.and_then(|cls| api.field_offset(cls, "character"));
        let control_cls = api.class_from_name(game_image, "", "FirstPersonControlSharp");
        let camera_off = control_cls.and_then(|cls| api.field_offset(cls, "playerCamera"));
        let skin_late_update_ptr = skin_cls
            .and_then(|cls| api.method_from_name(cls, "LateUpdate", 0))
            .and_then(|m| api.method_pointer(m));
        let skin_player_off = skin_cls.and_then(|cls| api.field_offset(cls, "playerMoveC"));
        let rotate_view =
            control_cls.and_then(|cls| api.method_from_name(cls, "且丟丄不丆丒下丄下", 4));
        let camera_cls = api.class_from_name(game_image, "", "FirstPersonCamera");
        let pitch_view =
            camera_cls.and_then(|cls| api.method_from_name(cls, "丑一丅不丟万专丞且", 5));

        let third_animation_off =
            skin_cls.and_then(|cls| api.field_offset_by_type(cls, "ThirdPersonAnimationWrapper"));
        let third_animation_cls =
            api.class_from_name(game_image, "", "ThirdPersonAnimationWrapper");
        let third_animation_speed = third_animation_cls
            .and_then(|cls| api.method_from_name(cls, "set_VelocityMagnitude", 1));

        let dmg_cls = api.class_from_name(game_image, "", "PlayerDamageable");
        let damageable_is_dead = dmg_cls.and_then(|cls| api.method_from_name(cls, "IsDead", 0));
        let damageable_is_enemy_to =
            dmg_cls.and_then(|cls| api.method_from_name(cls, "IsEnemyTo", 1));
        let damageable_get_max_health =
            dmg_cls.and_then(|cls| api.method_from_name(cls, "get_maxHealth", 0));

        Some(Self {
            update_ptr,
            gui_class: gui_class.map(|class| class as usize),
            fire_button_type: button_class
                .and_then(|class| api.reflection_type(class))
                .map(|object| object as usize),
            right_fire_button_off: gui_class
                .and_then(|class| api.field_offset(class, "rightFireButton")),
            get_component: game_object_class
                .and_then(|class| api.method_from_name(class, "GetComponent", 1)),
            can_fire_press: button_class
                .and_then(|class| api.method_from_name(class, "CanPress", 0)),
            set_fire_pressed: button_class
                .and_then(|class| api.method_from_name(class, "SetPressed", 1)),
            motion_hash_offsets: [
                "万丈丁丌丁与丗丈丅",
                "丄丌丛丞七万一下丈",
                "丕万丒丒丅丆丘丄丕",
                "与专一丗丕丛万丆丛",
            ]
            .map(|name| {
                api.class_from_name(game_image, "", "PlayerAnimationWrapper")
                    .and_then(|cls| api.field_offset(cls, name))
            }),
            model_renderer_offsets: [
                "playerBodyRenderer",
                "playerHeadRenderer",
                "playerArmsRenderer",
                "playerLegsRenderer",
            ]
            .map(|name| api.field_offset(player_cls, name)),
            fps_renderer_off: api.field_offset(player_cls, "defaultArmsMeshRenderer"),
            skin_name_off,
            nick_label_off,
            head_transform_off,
            cam_rot_broadcast_off,
            weapon_sounds_off,
            damageable_off,
            health_bar_off,
            control_off,
            character_off,
            camera_off,
            skin_late_update_ptr,
            animation_late_ptr: api
                .class_from_name(game_image, "", "PlayerAnimationWrapper")
                .and_then(|class| api.method_from_name(class, "LateUpdate", 0))
                .and_then(|method| api.method_pointer(method)),
            skin_player_off,
            held_rig_off: api
                .class_from_name(game_image, "", "FirstPersonControlSharp")
                .and_then(|cls| api.field_offset(cls, "playerGameObject")),
            weapon_points_off: ["weaponPoint", "weaponPointNotMine"].map(|name| {
                api.class_from_name(game_image, "", "PlayerAnimationWrapper")
                    .and_then(|cls| api.field_offset(cls, name))
            }),
            model_head_off: api
                .class_from_name(game_image, "", "PlayerAnimationWrapper")
                .and_then(|cls| api.field_offset(cls, "headBone")),
            model_root_off: api
                .class_from_name(game_image, "", "PlayerAnimationWrapper")
                .and_then(|cls| api.field_offset(cls, "rootBone")),
            equipped_weapon: api.method_from_name(player_cls, "与丁与业丛不丕丘世", 0),
            player_animation_off: skin_cls.and_then(|cls| api.field_offset(cls, "playerAnimation")),
            player_animator_off: api
                .class_from_name(game_image, "", "PlayerAnimationWrapper")
                .and_then(|cls| api.field_offset(cls, "animator")),
            third_animation_off,
            third_animation_speed,
            third_animator_off: third_animation_cls
                .and_then(|cls| api.field_offset(cls, "animator")),
            third_renderers_off: third_animation_cls
                .and_then(|cls| api.field_offset(cls, "playerRenderers")),
            rotate_view,
            pitch_view,
            skin_is_mine_off,
            skin_fps_obj_off,
            skin_arms_off: skin_cls.and_then(|cls| api.field_offset(cls, "armsRoot")),
            skin_body_layer_off,
            skin_head_obj_off,
            damageable_is_dead,
            damageable_is_enemy_to,
            damageable_get_max_health,
        })
    }
}
