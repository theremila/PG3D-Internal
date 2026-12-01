use super::maps::reference;
use super::*;

impl AutomationSdk {
    pub fn lobby_window(&self, unity: &UnitySdk, api: &Il2CppApi) -> Option<Object> {
        let lobby = api.static_field_object(self.lobby_instance?)?;
        let go = unity.component_game_object(api, lobby)?;
        (unity.game_object_active_in_hierarchy(api, go) == Some(true)).then_some(lobby)
    }
    /// MainMenuController::GoToGameModeHub(category = null, mode = null, map = null) -> void.
    pub fn open_hub(&self, api: &Il2CppApi, lobby: Object) -> bool {
        self.lobby_open_hub.is_some_and(|method| unsafe {
            api.invoke_checked(method, lobby, &mut [ptr::null_mut(); 3])
        })
    }

    pub fn results_window(&self, unity: &UnitySdk, api: &Il2CppApi) -> Option<Object> {
        let window = api.static_field_object(self.result_instance?)?;
        let active = |offset| {
            reference(window, offset).and_then(|go| unity.game_object_active_in_hierarchy(api, go))
        };
        let tournament = reference(window, self.result_tournament)
            .and_then(|view| unity.component_game_object(api, view))
            .and_then(|go| unity.game_object_active_in_hierarchy(api, go));
        let ends = self.result_end_panels.map(active);
        let finished = active(self.result_finished);
        let start = active(self.result_start);
        let reward = self
            .result_controls
            .as_ref()
            .and_then(|controls| controls.reward_visible(api, unity, window));
        let is_result = crate::core::matchmaking::is_results_window(
            finished,
            start,
            [ends[0], ends[1], ends[2], tournament, reward],
        );
        crate::core::diagnostics::record(
            crate::core::diagnostics::DiagChannel::ResultWindow,
            || {
                format!(
                    "[automation] result_window recognized={is_result} finished={finished:?} start={start:?} ends={ends:?} tournament={tournament:?} reward={reward:?}"
                )
            },
        );
        is_result.then_some(window)
    }

    pub fn recovery_window(&self, unity: &UnitySdk, api: &Il2CppApi) -> Option<Object> {
        let connection = api.static_field_object(self.connection_instance?)?;
        let panel = reference(connection, self.reconnect_interface)?;
        let go = unity.component_game_object(api, panel)?;
        (unity.game_object_active_in_hierarchy(api, go) == Some(true)).then_some(connection)
    }

    pub fn cancel_recovery(&self, api: &Il2CppApi, connection: Object) -> bool {
        self.connection_cancel
            .is_some_and(|method| unsafe { api.invoke_checked(method, connection, &mut []) })
    }
}
