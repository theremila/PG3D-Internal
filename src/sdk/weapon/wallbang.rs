use super::WeaponSdk;
use crate::core::damage::{WallPenetration, WeaponDamageProfile};
use crate::il2cpp::{Class, GcHandle, Il2CppApi, Object};
use crate::memory;

pub(super) struct WallbangBindings {
    flags: [usize; 3],
    unsupported: [usize; 8],
}
impl WallbangBindings {
    pub(super) fn resolve(api: &Il2CppApi, class: Class) -> Option<Self> {
        let off = |name| api.field_offset(class, name);
        Some(Self {
            flags: [
                off("bulletBreakout")?,
                off("bulletSuperBreakout")?,
                off("railgunStopAtWall")?,
            ],
            unsupported: [
                off("bazooka")?,
                off("isMelee")?,
                off("flamethrower")?,
                off("snowStorm")?,
                off("shocker")?,
                off("isChargeOrbital")?,
                off("isDash")?,
                off("isSectorsAOE")?,
            ],
        })
    }
    fn supports(&self, weapon: Object) -> bool {
        !weapon.is_null()
            && self
                .unsupported
                .iter()
                .all(|offset| unsafe { memory::read::<u8>(weapon as usize + offset) == 0 })
    }
}

pub struct WallbangScope<'a> {
    api: &'a Il2CppApi,
    handle: GcHandle,
    bindings: &'a WallbangBindings,
    previous: [u8; 3],
    _thread: std::marker::PhantomData<std::rc::Rc<()>>,
}
impl Drop for WallbangScope<'_> {
    fn drop(&mut self) {
        if let Some(weapon) = self.api.retained_object(self.handle) {
            for (offset, value) in self.bindings.flags.iter().zip(self.previous) {
                unsafe { memory::write(weapon as usize + offset, value) };
            }
        }
        self.api.release_object(self.handle);
    }
}
impl WeaponSdk {
    pub fn begin_wallbang<'a>(
        &'a self,
        api: &'a Il2CppApi,
        weapon: Object,
    ) -> Option<WallbangScope<'a>> {
        let bindings = self.wallbang.as_ref()?;
        if !bindings.supports(weapon) {
            return None;
        }
        let handle = api.retain_object(weapon)?;
        let previous = bindings
            .flags
            .map(|offset| unsafe { memory::read::<u8>(weapon as usize + offset) });
        for (offset, value) in bindings.flags.iter().zip([1_u8, 1, 0]) {
            unsafe { memory::write(weapon as usize + offset, value) };
        }
        Some(WallbangScope {
            api,
            handle,
            bindings,
            previous,
            _thread: std::marker::PhantomData,
        })
    }
    pub fn wallbang_profile(&self, weapon: Object, profile: &mut WeaponDamageProfile) {
        if self
            .wallbang
            .as_ref()
            .is_some_and(|bindings| bindings.supports(weapon))
        {
            profile.penetration = WallPenetration::SuperBreakout;
        }
    }
}
