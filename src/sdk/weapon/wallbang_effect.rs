use crate::il2cpp::{Il2CppApi, Image, Object};
use crate::memory;
use std::ffi::c_void;

/// Native "BreakOutAllWeapons" skips environment loss in the shared hit-list
/// processor. It does not remove damageable piercing loss or projectile impacts.
pub const BREAK_OUT_ALL_WEAPONS: i32 = 33;

pub struct WallbangEffectBindings {
    pub query_ptr: *mut c_void,
    owner: usize,
    effects: usize,
}

impl WallbangEffectBindings {
    pub fn resolve(api: &Il2CppApi, image: Image) -> Option<Self> {
        let player = api.class_from_name(image, "", "Player_move_c")?;
        let effects = api.class_from_name(image, "", "丙一丒丄丂丈与东不")?;
        // Verified instance bool query: RVA 0x9F8F40, token 0x0600D457 in
        // c0ff64be. Resolve the enum overload, never bind by arity alone.
        let query =
            api.method_with_signature(effects, "丑丛七与不丒丙丝丗", &["丒丏三七业丈上丗丒"])?;
        let query_ptr = api.method_pointer(query)?;
        if query_ptr.is_null() {
            return None;
        }
        Some(Self {
            query_ptr,
            owner: api.field_offset(effects, "业下丁一不东丙丈丛")?,
            effects: api.field_offset(player, "丄丏上丛上七与丅专")?,
        })
    }

    /// Called only with the live receiver of the native effect query. Its owner
    /// reference keeps the player reachable during this synchronous callback;
    /// neither identity is cached or retained beyond the call.
    pub fn owner(&self, receiver: Object) -> Option<Object> {
        if receiver.is_null() {
            return None;
        }
        let owner = unsafe { memory::read::<Object>(receiver as usize + self.owner) };
        if owner.is_null() {
            return None;
        }
        let effects = unsafe { memory::read::<Object>(owner as usize + self.effects) };
        (effects == receiver).then_some(owner)
    }
}
