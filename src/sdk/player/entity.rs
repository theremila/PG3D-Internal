use super::PlayerSdk;
use crate::il2cpp::Il2CppApi;
use crate::il2cpp::Object;
use crate::memory;
use crate::sdk::unity::UnitySdk;
use crate::unity::Vec3;
use std::ffi::c_void;

impl PlayerSdk {
    pub fn equipped_weapon(&self, api: &Il2CppApi, player: Object) -> Option<Object> {
        let weapon = unsafe { api.invoke(self.equipped_weapon?, player, &mut []) };
        if weapon.is_null() { None } else { Some(weapon) }
    }

    pub fn current_weapon(&self, player: Object) -> Option<Object> {
        let off = self.weapon_sounds_off?;
        let ptr = unsafe { memory::read::<usize>(player as usize + off) };
        if ptr == 0 { None } else { Some(ptr as Object) }
    }

    pub fn camera_rotation_broadcast(&self, player: Object) -> Option<Object> {
        let off = self.cam_rot_broadcast_off?;
        let ptr = unsafe { memory::read::<usize>(player as usize + off) };
        if ptr == 0 { None } else { Some(ptr as Object) }
    }

    pub fn head_position(&self, api: &Il2CppApi, unity: &UnitySdk, player: Object) -> Option<Vec3> {
        let off = self.head_transform_off?;
        let tr = unsafe { memory::read::<usize>(player as usize + off) };
        if tr == 0 {
            return None;
        }
        unity.transform_position(api, tr as Object)
    }

    /// Reads `player.mySkinName.isMine` directly from memory (zero IL2CPP calls).
    pub fn is_local(&self, player: Object) -> bool {
        let (Some(skin_off), Some(mine_off)) = (self.skin_name_off, self.skin_is_mine_off) else {
            return false;
        };
        let skin = unsafe { memory::read::<usize>(player as usize + skin_off) };
        if skin == 0 {
            return false;
        }
        unsafe { memory::read::<u8>(skin + mine_off) != 0 }
    }

    fn damageable(&self, player: Object) -> Option<Object> {
        let off = self.damageable_off?;
        let ptr = unsafe { memory::read::<usize>(player as usize + off) };
        if ptr == 0 { None } else { Some(ptr as Object) }
    }

    pub fn is_dead(&self, api: &Il2CppApi, player: Object) -> bool {
        let (Some(dmg), Some(method)) = (self.damageable(player), self.damageable_is_dead) else {
            return false;
        };
        let res = unsafe { api.invoke(method, dmg, &mut []) };
        unsafe { api.unbox::<bool>(res) }.unwrap_or(false)
    }

    /// Uses `PlayerDamageable::IsEnemyTo(local_player)`. Defaults to `true` if unavailable.
    pub fn is_enemy_to(&self, api: &Il2CppApi, player: Object, local_player: Object) -> bool {
        if local_player.is_null() {
            return true;
        }
        let (Some(dmg), Some(method)) = (self.damageable(player), self.damageable_is_enemy_to)
        else {
            return true;
        };
        let mut args: [*mut c_void; 1] = [local_player];
        let res = unsafe { api.invoke(method, dmg, &mut args) };
        unsafe { api.unbox::<bool>(res) }.unwrap_or(true)
    }

    /// Returns `(current_health, max_health)`.
    pub fn health(&self, api: &Il2CppApi, player: Object) -> (f32, f32) {
        let max_hp = self
            .damageable(player)
            .and_then(|dmg| {
                let method = self.damageable_get_max_health?;
                let res = unsafe { api.invoke(method, dmg, &mut []) };
                unsafe { api.unbox::<f32>(res) }
            })
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(100.0);

        if let Some(hb_off) = self.health_bar_off {
            let hb = unsafe { memory::read::<usize>(player as usize + hb_off) };
            if hb != 0 {
                let cur = unsafe { memory::read::<f32>(hb + 0x48) };
                if cur.is_finite() && cur > 0.0 {
                    if cur <= 1.0 {
                        return (cur * max_hp, max_hp);
                    }
                    if cur <= max_hp * 2.0 {
                        return (cur.min(max_hp), max_hp);
                    }
                }
            }
        }

        (max_hp, max_hp)
    }

    pub fn name(&self, api: &Il2CppApi, unity: &UnitySdk, player: Object) -> Option<String> {
        let off = self.nick_label_off?;
        let text_mesh = unsafe { memory::read::<usize>(player as usize + off) };
        if text_mesh == 0 {
            return None;
        }
        unity.text_mesh_text(api, text_mesh as Object)
    }
}
