use super::*;

impl AutomationSdk {
    pub fn respawn_window(&self, api: &Il2CppApi) -> Option<Object> {
        self.respawn_instance
            .and_then(|field| api.static_field_object(field))
    }

    pub fn respawn_shown(&self, api: &Il2CppApi) -> Option<bool> {
        // A resolved singleton field with a null value means the window has
        // closed/destroyed itself, not that metadata resolution failed.
        let field = self.respawn_instance?;
        let Some(window) = api.static_field_object(field) else {
            return Some(false);
        };
        unsafe { api.unbox::<bool>(api.invoke(self.respawn_is_shown?, window, &mut [])) }
    }

    pub fn respawn_ready(&self, api: &Il2CppApi, window: Object) -> bool {
        let shown = self
            .respawn_is_shown
            .and_then(|m| unsafe { api.unbox::<bool>(api.invoke(m, window, &mut [])) })
            .unwrap_or(false);
        let can_close = self
            .respawn_can_close
            .and_then(|m| unsafe { api.unbox::<bool>(api.invoke(m, window, &mut [])) })
            .unwrap_or(false);
        shown && can_close
    }

    pub fn request_respawn(&self, api: &Il2CppApi, window: Object) -> bool {
        self.respawn_go_battle
            .is_some_and(|m| unsafe { api.invoke_checked(m, window, &mut []) })
    }
}
