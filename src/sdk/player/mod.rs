use std::ffi::c_void;

use crate::il2cpp::{Class, Field, Il2CppApi, Image, Method};

pub struct PlayerSdk {
    pub update_ptr: *mut c_void,
    pub fixed_update_ptr: Option<*mut c_void>,
    pub shoot_rocket_ptr: Option<*mut c_void>,
    pub synch_serialize_ptr: Option<*mut c_void>,
    synch_player_off: Option<usize>,
    synch_transform_off: Option<usize>,
    stream_writing_off: Option<usize>,
    bullet_mask_method: Option<Method>,
    pending_rockets_off: Option<usize>,
    is_immortal_method: Option<Method>,
    temp_invuln_off: Option<usize>,

    gui_instance_field: Option<Field>,
    fire_button_type: Option<usize>,
    right_fire_button_off: Option<usize>,
    get_component: Option<Method>,
    set_fire_pressed: Option<Method>,
    get_fire_pressed: Option<Method>,
    can_fire_press: Option<Method>,
    motion_hash_offsets: [Option<usize>; 4],
    model_renderer_offsets: [Option<usize>; 4],
    fps_renderer_off: Option<usize>,
    skin_name_off: Option<usize>,
    nick_label_off: Option<usize>,
    head_collider_off: Option<usize>,
    head_transform_off: Option<usize>,
    cam_rot_broadcast_off: Option<usize>,
    weapon_sounds_off: Option<usize>,
    damageable_off: Option<usize>,
    health_bar_off: Option<usize>,
    mech_health_bar_off: Option<usize>,
    is_mech_off: Option<usize>,
    hb_max_health_off: usize,
    hb_max_armor_off: usize,
    hb_cur_health_off: usize,
    hb_cur_armor_off: usize,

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
    damageable_absorption_scale: Option<Method>,
}

mod animation;
mod entity;
mod input;
mod model;
mod network;

// Resolved metadata is immutable. Engine invocations remain on the game thread.
unsafe impl Send for PlayerSdk {}
unsafe impl Sync for PlayerSdk {}

impl PlayerSdk {
    pub fn resolve(api: &Il2CppApi, game_image: Image) -> Option<Self> {
        let field = |cls: Option<Class>, name| cls.and_then(|c| api.field_offset(c, name));
        let method =
            |cls: Option<Class>, name, args| cls.and_then(|c| api.method_from_name(c, name, args));
        let method_ptr = |cls: Option<Class>, name, args| {
            method(cls, name, args).and_then(|m| api.method_pointer(m))
        };
        let game_cls = |ns, name| api.class_from_name(game_image, ns, name);

        let player_cls = game_cls("", "Player_move_c")?;
        let update_ptr = api.method_pointer(api.method_from_name(player_cls, "Update", 0)?)?;

        let synch_cls = game_cls("", "PlayerSynchStream");
        let stream_cls = game_cls("", "东专万与丐丆丗专且");
        let hb_cls = game_cls("PGCompany.Gui", "HealthBarByMeshRenderer");
        let skin_cls = game_cls("", "SkinName");
        let gui_cls = game_cls("", "InGameGUI");
        let button_cls = game_cls("", "FireTouchButton");
        let touch_cls = game_cls("", "TouchButton");
        let control_cls = game_cls("", "FirstPersonControlSharp");
        let camera_cls = game_cls("", "FirstPersonCamera");
        let anim_cls = game_cls("", "PlayerAnimationWrapper");
        let third_anim_cls = game_cls("", "ThirdPersonAnimationWrapper");
        let dmg_cls = game_cls("", "PlayerDamageable");
        let game_object_cls = api
            .find_image(api.domain_get(), "UnityEngine.CoreModule")
            .and_then(|img| api.class_from_name(img, "UnityEngine", "GameObject"));

        Some(Self {
            update_ptr,
            fixed_update_ptr: method_ptr(Some(player_cls), "FixedUpdate", 0),
            shoot_rocket_ptr: method_ptr(Some(player_cls), "与丈丐七业专万不东", 4),
            synch_serialize_ptr: method_ptr(synch_cls, "OnPhotonSerializeView", 2),
            synch_player_off: field(synch_cls, "playerMovec"),
            synch_transform_off: field(synch_cls, "上丅三丂业丑万丐丟"),
            stream_writing_off: field(stream_cls, "专业丝与业丝下七丛"),
            bullet_mask_method: api.method_from_name(player_cls, "丆丝丄丘万三丗丘东", 0),
            pending_rockets_off: api.field_offset(player_cls, "丅丞世业上丘丗丏丒"),
            is_immortal_method: api.method_from_name(player_cls, "丛丏丑专丞丂丞丏丐", 0),
            temp_invuln_off: api.field_offset(player_cls, "丙三丏丂丕世丄丛丆"),
            gui_instance_field: gui_cls.and_then(|c| api.field_from_name(c, "丒且丂丆七丌丄丏上")),
            fire_button_type: button_cls
                .and_then(|c| api.reflection_type(c))
                .map(|obj| obj as usize),
            right_fire_button_off: field(gui_cls, "rightFireButton"),
            get_component: method(game_object_cls, "GetComponent", 1),
            can_fire_press: method(button_cls, "CanPress", 0),
            get_fire_pressed: method(touch_cls, "get_isPressed", 0),
            set_fire_pressed: method(button_cls, "SetPressed", 1),
            motion_hash_offsets: [
                "万丈丁丌丁与丗丈丅",
                "丄丌丛丞七万一下丈",
                "丕万丒丒丅丆丘丄丕",
                "与专一丗丕丛万丆丛",
            ]
            .map(|name| field(anim_cls, name)),
            model_renderer_offsets: [
                "playerBodyRenderer",
                "playerHeadRenderer",
                "playerArmsRenderer",
                "playerLegsRenderer",
            ]
            .map(|name| api.field_offset(player_cls, name)),
            fps_renderer_off: api.field_offset(player_cls, "defaultArmsMeshRenderer"),
            skin_name_off: api.field_offset(player_cls, "mySkinName"),
            nick_label_off: api.field_offset(player_cls, "nickLabel"),
            head_collider_off: api.field_offset(player_cls, "headCollider"),
            head_transform_off: api
                .field_offset(player_cls, "PlayerHeadTransform")
                .or_else(|| api.field_offset(player_cls, "headColliderPivot")),
            cam_rot_broadcast_off: api.field_offset(player_cls, "cameraRotationBroadcast"),
            weapon_sounds_off: api.field_offset_by_type(player_cls, "WeaponSounds"),
            damageable_off: api.field_offset_by_type(player_cls, "PlayerDamageable"),
            health_bar_off: api.field_offset(player_cls, "HealthBarByMeshRendererPlayerBody"),
            mech_health_bar_off: api.field_offset(player_cls, "HealthBarByMeshRendererMechBody"),
            is_mech_off: api.field_offset(player_cls, "丁且丒丈丑丆丈丑丙"),
            hb_max_health_off: field(hb_cls, "丑万下丞丘丞丗丄丟").unwrap_or(0x50),
            hb_max_armor_off: field(hb_cls, "丘且丑三丗丝丄丝丁").unwrap_or(0x54),
            hb_cur_health_off: field(hb_cls, "专丞万丂且丞丁专丂").unwrap_or(0x58),
            hb_cur_armor_off: field(hb_cls, "丆丘丛丆丕且丌不丁").unwrap_or(0x5C),
            control_off: field(skin_cls, "firstPersonControl"),
            character_off: field(skin_cls, "character"),
            camera_off: field(control_cls, "playerCamera"),
            skin_late_update_ptr: method_ptr(skin_cls, "LateUpdate", 0),
            animation_late_ptr: method_ptr(anim_cls, "LateUpdate", 0),
            skin_player_off: field(skin_cls, "playerMoveC"),
            player_animation_off: field(skin_cls, "playerAnimation"),
            model_head_off: field(anim_cls, "headBone"),
            model_root_off: field(anim_cls, "rootBone"),
            weapon_points_off: ["weaponPoint", "weaponPointNotMine"]
                .map(|name| field(anim_cls, name)),
            held_rig_off: field(control_cls, "playerGameObject"),
            equipped_weapon: api.method_from_name(player_cls, "与丁与业丛不丕丘世", 0),
            player_animator_off: field(anim_cls, "animator"),
            third_animation_off: skin_cls
                .and_then(|c| api.field_offset_by_type(c, "ThirdPersonAnimationWrapper")),
            third_animation_speed: method(third_anim_cls, "set_VelocityMagnitude", 1),
            third_renderers_off: field(third_anim_cls, "playerRenderers"),
            third_animator_off: field(third_anim_cls, "animator"),
            rotate_view: method(control_cls, "且丟丄不丆丒下丄下", 4),
            pitch_view: method(camera_cls, "丑一丅不丟万专丞且", 5),
            skin_is_mine_off: field(skin_cls, "isMine"),
            skin_fps_obj_off: field(skin_cls, "FPSplayerObject"),
            skin_arms_off: field(skin_cls, "armsRoot"),
            skin_body_layer_off: field(skin_cls, "bodyLayer"),
            skin_head_obj_off: field(skin_cls, "headObj"),
            damageable_is_dead: method(dmg_cls, "IsDead", 0),
            damageable_is_enemy_to: method(dmg_cls, "IsEnemyTo", 1),
            damageable_get_max_health: method(dmg_cls, "get_maxHealth", 0),
            damageable_absorption_scale: method(dmg_cls, "丕与丆丟丄与且世下", 3),
        })
    }
}
