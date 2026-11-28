use super::PlayerSdk;
use crate::{
    il2cpp::{Il2CppApi, Object},
    memory,
};
use std::ptr;
impl PlayerSdk {
    pub fn stream_is_writing(&self, stream: Object) -> bool {
        !stream.is_null()
            && self
                .stream_writing_off
                .is_some_and(|off| unsafe { memory::read::<u8>(stream as usize + off) != 0 })
    }
    pub fn synch_player(&self, synch: Object) -> Option<Object> {
        if synch.is_null() {
            return None;
        }
        let player = unsafe { memory::read::<usize>(synch as usize + self.synch_player_off?) };
        (player != 0).then_some(player as Object)
    }
    pub fn synch_body_transform(&self, synch: Object) -> Option<Object> {
        if synch.is_null() {
            return None;
        }
        let transform =
            unsafe { memory::read::<usize>(synch as usize + self.synch_transform_off?) };
        (transform != 0).then_some(transform as Object)
    }
    pub fn bullet_raycast_mask(&self, api: &Il2CppApi) -> Option<i32> {
        let value = unsafe { api.invoke(self.bullet_mask_method?, ptr::null_mut(), &mut []) };
        unsafe { api.unbox::<i32>(value) }
    }
}
