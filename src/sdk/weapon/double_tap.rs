use crate::il2cpp::{Il2CppApi, Image};
use std::ffi::c_void;

pub const EMISSION_COUNT: usize = 7;

pub(super) fn resolve_emissions(
    api: &Il2CppApi,
    image: Image,
) -> [Option<*mut c_void>; EMISSION_COUNT] {
    let class = api.class_from_name(image, "", "Player_move_c");
    [
        "与丁丄丝丂丒丐丘丘",
        "下丂下丙下丏东丞上",
        "丛丏丂丞丏丗丂丂丆",
        "丑不丂世七丟丁下世",
        "丙丘丕丝且丒丌且丐",
        "丏丙丟丁丌丂万丅丗",
        "一万七丟世丛丘丑丗",
    ]
    .map(|name| {
        let method = api.method_with_signature(class?, name, &["WeaponSounds"])?;
        api.method_pointer(method)
    })
}
