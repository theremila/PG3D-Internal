use super::*;
#[test]
fn gameplay_contexts_include_classic_and_br_vehicle_states() {
    for state in [
        0, 1, 2, 3, 4, 5, 7, 8, 9, 10, 11, 12, 13, 15, 16, 17, 18, 19, 20,
    ] {
        assert!(is_gameplay_context(state));
    }
}
#[test]
fn interface_br_map_scores_and_unknown_states_are_not_gameplay() {
    for state in [-1, 6, 14, 21, 22, i32::MAX] {
        assert!(!is_gameplay_context(state));
    }
}
