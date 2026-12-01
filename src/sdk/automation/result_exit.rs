use super::*;

impl AutomationSdk {
    pub fn process_results(&self, unity: &UnitySdk, api: &Il2CppApi, window: Object) -> bool {
        if self.results_window(unity, api) != Some(window) {
            return false;
        }
        let Some(controls) = self.result_controls.as_ref() else {
            return false;
        };
        match controls.step(api, unity, window) {
            crate::core::results::ResultStep::Wait => true,
            crate::core::results::ResultStep::AdvanceReward => controls.advance(api, unity, window),
            crate::core::results::ResultStep::AdvanceTournament => {
                controls.advance_tournament(api, unity, window)
            }
            crate::core::results::ResultStep::AcceptReward => controls.accept(api, unity, window),
            crate::core::results::ResultStep::Leave => self
                .result_leave
                .is_some_and(|method| unsafe { api.invoke_checked(method, window, &mut []) }),
        }
    }
}
