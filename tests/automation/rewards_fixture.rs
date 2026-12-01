use std::{cell::Cell, ffi::c_void};
type Object = *mut c_void;
type Method = usize;
#[path = "../../src/core/results.rs"]
pub mod results;
mod core {
    pub use crate::results;
}
use results::{ResultStep, ResultUi};
struct UnitySdk;
struct Il2CppApi {
    calls: Cell<usize>,
    advances: Cell<usize>,
    accepted: bool,
}
impl Il2CppApi {
    unsafe fn invoke_checked(&self, _: Method, _: Object, _: &mut [Object]) -> bool {
        self.calls.set(self.calls.get() + 1);
        self.accepted
    }
}
struct ResultsSdk {
    ui: ResultUi,
}
impl ResultsSdk {
    fn step(&self, _: &Il2CppApi, _: &UnitySdk, _: Object) -> ResultStep {
        self.ui.step()
    }
    fn advance(&self, api: &Il2CppApi, _: &UnitySdk, _: Object) -> bool {
        api.advances.set(api.advances.get() + 1);
        true
    }
    fn advance_tournament(&self, api: &Il2CppApi, unity: &UnitySdk, window: Object) -> bool {
        self.advance(api, unity, window)
    }
    fn accept(&self, api: &Il2CppApi, _: &UnitySdk, _: Object) -> bool {
        api.advances.set(api.advances.get() + 1);
        true
    }
}
struct AutomationSdk {
    result_leave: Option<Method>,
    result_controls: Option<ResultsSdk>,
    current_results: Option<Object>,
}
impl AutomationSdk {
    fn results_window(&self, _: &UnitySdk, _: &Il2CppApi) -> Option<Object> {
        self.current_results
    }
}
#[path = "../../src/sdk/automation/result_exit.rs"]
mod result_exit;
fn setup() -> (AutomationSdk, Il2CppApi, Object) {
    let window = std::ptr::dangling_mut::<c_void>();
    let sdk = AutomationSdk {
        result_leave: Some(1),
        current_results: Some(window),
        result_controls: Some(ResultsSdk {
            ui: ResultUi {
                advance: Some(false),
                accept: Some(false),
                continue_ready: Some(true),
                reward_window: Some(false),
                tournament_continue: None,
            },
        }),
    };
    (
        sdk,
        Il2CppApi {
            calls: Cell::new(0),
            advances: Cell::new(0),
            accepted: true,
        },
        window,
    )
}
#[test]
fn completed_reward_flow_allows_normal_exit() {
    let (sdk, api, window) = setup();
    assert!(sdk.process_results(&UnitySdk, &api, window));
    assert_eq!(api.calls.get(), 1);
}
#[test]
fn stale_or_non_results_window_cannot_exit() {
    let (mut sdk, api, window) = setup();
    sdk.current_results = None;
    assert!(!sdk.process_results(&UnitySdk, &api, window));
    sdk.current_results = Some(2_usize as Object);
    assert!(!sdk.process_results(&UnitySdk, &api, window));
    assert_eq!(api.calls.get(), 0);
}
#[test]
fn pending_rewards_wait_or_advance_without_exiting() {
    let (mut sdk, api, window) = setup();
    sdk.result_controls.as_mut().unwrap().ui = ResultUi::default();
    for _ in 0..100 {
        assert!(sdk.process_results(&UnitySdk, &api, window));
    }
    assert_eq!(api.calls.get(), 0);
    sdk.result_controls.as_mut().unwrap().ui.advance = Some(true);
    assert!(sdk.process_results(&UnitySdk, &api, window));
    assert_eq!(api.advances.get(), 1);
    assert_eq!(api.calls.get(), 0);
}
#[test]
fn unavailable_bindings_or_failed_exit_do_not_report_success() {
    let (mut sdk, mut api, window) = setup();
    sdk.result_leave = None;
    assert!(!sdk.process_results(&UnitySdk, &api, window));
    sdk.result_leave = Some(1);
    api.accepted = false;
    assert!(!sdk.process_results(&UnitySdk, &api, window));
    sdk.result_controls = None;
    assert!(!sdk.process_results(&UnitySdk, &api, window));
}
