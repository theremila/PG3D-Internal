//! Observe live components from their own Update hooks. Never scan the Unity scene.
use crate::{
    il2cpp::{Il2CppApi, Image, Method, Object},
    memory,
};
use std::ffi::c_void;
#[path = "world/bonus.rs"]
pub mod bonus;
pub const CLASS_COUNT: usize = 7;
#[derive(Clone, Copy)]
pub struct WorldClass {
    pub update: Option<*mut c_void>,
    dead: Option<Method>,
    enemy: Option<Method>,
    maximum: Option<Method>,
    health: Option<usize>,
    body: Option<usize>,
    aim_collider: Option<Method>,
    respawning: Option<usize>,
    bonus_type: Option<usize>,
    active: Option<usize>,
    picked_up: Option<usize>,
    weapon_name: Option<Method>,
}
pub struct WorldSdk {
    pub classes: [Option<WorldClass>; CLASS_COUNT],
}
unsafe impl Send for WorldSdk {}
unsafe impl Sync for WorldSdk {}
impl WorldSdk {
    pub fn resolve(api: &Il2CppApi, image: Image) -> Self {
        let classes = [
            ("Rilisoft", "PetEngine"),
            ("", "TurretControllerScene"),
            ("", "BonusPickup"),
            ("PickUpObjectSystem", "PickUpObject"),
            ("", "TurretController"),
            ("", "BonusItem"),
            ("", "WeaponBonusItem"),
        ]
        .map(|(ns, name)| {
            let class = api.class_from_name(image, ns, name)?;
            let method = |name, arity| api.method_from_name(class, name, arity);
            let (active, picked_up, bonus_type) = if name == "BonusItem" {
                (
                    Some(api.field_offset(class, "isActive")?),
                    Some(api.field_offset(class, "isPickedUp")?),
                    Some(api.field_offset(class, "type")?),
                )
            } else {
                (None, None, api.field_offset(class, "myType"))
            };
            Some(WorldClass {
                update: method(
                    if name == "BonusItem" {
                        "UpdateBonus"
                    } else {
                        "Update"
                    },
                    0,
                )
                .and_then(|m| api.method_pointer(m)),
                dead: method("IsDead", 0),
                enemy: method("IsEnemyTo", 1),
                maximum: method("get_maxHealth", 0),
                health: api.field_offset(class, "health"),
                body: api.field_offset(class, "BodyCollider"),
                aim_collider: method("get_aimCollider", 0),
                respawning: api.field_offset(class, "isRespawning"),
                bonus_type,
                active,
                picked_up,
                weapon_name: method("GetWeaponName", 0),
            })
        });
        Self { classes }
    }
}
impl WorldClass {
    pub fn active(&self, api: &Il2CppApi, object: Object, target: bool) -> bool {
        if self
            .active
            .is_some_and(|offset| !unsafe { memory::read::<bool>(object as usize + offset) })
            || self
                .picked_up
                .is_some_and(|offset| unsafe { memory::read::<bool>(object as usize + offset) })
        {
            return false;
        }
        if self
            .respawning
            .is_some_and(|offset| unsafe { memory::read::<bool>(object as usize + offset) })
        {
            return false;
        }
        !target || self.dead.is_some_and(|method| unsafe { api.unbox::<bool>(api.invoke(method, object, &mut [])) } == Some(false))
    }
    pub fn enemy(&self, api: &Il2CppApi, object: Object, local: Object) -> bool {
        !local.is_null() && self.enemy.is_some_and(|method| unsafe { api.unbox::<bool>(api.invoke(method, object, &mut [local])) } == Some(true))
    }
    pub fn health(&self, api: &Il2CppApi, object: Object) -> (f32, f32, bool) {
        let maximum = self
            .maximum
            .and_then(|m| unsafe { api.unbox::<f32>(api.invoke(m, object, &mut [])) })
            .unwrap_or(0.0);
        let health = self
            .health
            .map(|off| unsafe { memory::read::<f32>(object as usize + off) });
        (health.unwrap_or(maximum), maximum, health.is_some())
    }
    pub fn collider(&self, api: &Il2CppApi, object: Object) -> Option<Object> {
        if let Some(method) = self.aim_collider {
            let collider = unsafe { api.invoke(method, object, &mut []) };
            if !collider.is_null() {
                return Some(collider);
            }
        }
        let object = unsafe { memory::read::<Object>(object as usize + self.body?) };
        (!object.is_null()).then_some(object)
    }
    pub fn bonus_kind(&self, object: Object) -> Option<i32> {
        Some(unsafe { memory::read::<i32>(object as usize + self.bonus_type?) })
    }
    pub fn name(&self, api: &Il2CppApi, object: Object) -> Option<String> {
        unsafe { api.read_string(api.invoke(self.weapon_name?, object, &mut [])) }
    }
}
