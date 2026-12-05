use crate::il2cpp::{Il2CppApi, Image, Object};
use crate::memory;
use std::ffi::c_void;

pub struct WallbangBallisticBindings {
    pub fixed_update_ptr: *mut c_void,
    pub start_bullet_ptr: *mut c_void,
    bullet_weapon: usize,
    bullet_context: usize,
    context_weapon: usize,
    weapon_owner: usize,
}

impl WallbangBallisticBindings {
    pub fn resolve(api: &Il2CppApi, image: Image) -> Option<Self> {
        let bullet = api.class_from_name(image, "", "BallisticBullet")?;
        let context = api.class_from_name(image, "PGCompany.Gui", "丈三丂专丕上丟丄三")?;
        let weapon = api.class_from_name(image, "", "WeaponSounds")?;
        // c0ff64be: FixedUpdate 0x2243E00 / 0x060049B4;
        // StartBullet 0x22441D0 / 0x060049B1. Win64 passes Vector3 and
        // RaycastHit value arguments indirectly; detours forward those pointers.
        let fixed_update_ptr =
            api.method_pointer(api.method_with_signature(bullet, "FixedUpdate", &[])?)?;
        let start_bullet_ptr = api.method_pointer(api.method_with_signature(
            bullet,
            "StartBullet",
            &[
                "PGCompany.Gui.丈三丂专丕上丟丄三",
                "UnityEngine.Vector3",
                "UnityEngine.Vector3",
                "UnityEngine.Vector3",
                "System.Boolean",
                "UnityEngine.RaycastHit",
            ],
        )?)?;
        if fixed_update_ptr.is_null() || start_bullet_ptr.is_null() {
            return None;
        }
        Some(Self {
            fixed_update_ptr,
            start_bullet_ptr,
            bullet_weapon: api.field_offset(bullet, "丁上丟业一丕丝专丝")?,
            bullet_context: api.field_offset(bullet, "一丕且万丟东丗丒专")?,
            context_weapon: api.field_offset(context, "丏丌丒七丟丌丟专与")?,
            weapon_owner: api.field_offset(weapon, "与万丙丛丗丙丆丌且")?,
        })
    }

    /// Only call with live native callback arguments. Resolve identities afresh
    /// each call: pooled bullets can replace both context and weapon.
    pub fn owner(&self, bullet: Object) -> Option<Object> {
        if bullet.is_null() {
            return None;
        }
        let context = unsafe { memory::read::<Object>(bullet as usize + self.bullet_context) };
        let weapon = self.context_weapon(context)?;
        let cached = unsafe { memory::read::<Object>(bullet as usize + self.bullet_weapon) };
        if cached != weapon {
            return None;
        }
        self.weapon_owner(weapon)
    }

    /// StartBullet queries physics before returning and before a pooled receiver
    /// can be trusted to contain this shot. Use its incoming context instead.
    pub fn start_owner(&self, bullet: Object, context: Object) -> Option<Object> {
        if bullet.is_null() {
            return None;
        }
        self.weapon_owner(self.context_weapon(context)?)
    }

    fn context_weapon(&self, context: Object) -> Option<Object> {
        if context.is_null() {
            return None;
        }
        let weapon = unsafe { memory::read::<Object>(context as usize + self.context_weapon) };
        (!weapon.is_null()).then_some(weapon)
    }

    fn weapon_owner(&self, weapon: Object) -> Option<Object> {
        let owner = unsafe { memory::read::<Object>(weapon as usize + self.weapon_owner) };
        (!owner.is_null()).then_some(owner)
    }
}
