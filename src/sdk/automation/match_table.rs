use super::{maps::reference, *};

impl AutomationSdk {
    pub fn match_table_window(&self, api: &Il2CppApi, unity: &UnitySdk) -> Option<Object> {
        let window = api.static_field_object(self.result_instance?)?;
        let start = reference(window, self.result_start)
            .and_then(|go| unity.game_object_active_in_hierarchy(api, go));
        let finished = reference(window, self.result_finished)
            .and_then(|go| unity.game_object_active_in_hierarchy(api, go));
        crate::core::matchmaking::is_briefing_window(finished, start).then_some(window)
    }

    pub fn leave_match_table(&self, api: &Il2CppApi, unity: &UnitySdk, window: Object) -> bool {
        if self.match_table_window(api, unity) != Some(window) {
            return false;
        }
        let Some(controls) = &self.result_controls else {
            return false;
        };
        if controls.reward_visible(api, unity, window) != Some(false)
            || self.progression_visible(api, unity)
        {
            return false;
        }
        self.result_leave
            .is_some_and(|method| unsafe { api.invoke_checked(method, window, &mut []) })
    }
}
