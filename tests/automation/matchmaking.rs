use super::*;
#[test]
fn mode_ids_and_cached_hidden_model_do_not_skip_navigation() {
    assert_eq!(hub_mode_for_game(0), Some(2));
    assert_eq!(hub_mode_for_game(2), Some(1));
    assert_eq!(hub_mode_for_game(35), Some(39));
    assert_eq!(hub_mode_for_game(999), None);
    assert!(!selected_mode_ready(2, Some(2), None, Some(false)));
    assert!(!selected_mode_ready(2, Some(1), None, Some(true)));
    assert!(selected_mode_ready(2, Some(2), None, Some(true)));
}
#[test]
fn tournament_custom_screen_does_not_require_classic_selected_model() {
    assert!(selected_mode_ready(39, None, Some(39), Some(true)));
    assert!(!selected_mode_ready(39, None, Some(39), Some(false)));
    assert!(!selected_mode_ready(39, None, None, Some(true)));
    assert!(!selected_mode_ready(2, None, Some(39), Some(true)));
}
#[test]
fn briefing_is_not_a_match_result_even_with_shared_root_active() {
    assert!(!is_results_window(Some(true), Some(true), [Some(false); 3]));
    assert!(!is_results_window(Some(true), Some(true), [Some(true); 3]));
}
#[test]
fn every_end_panel_is_recognized_after_briefing_closes() {
    for index in 0..3 {
        let mut ends = [Some(false); 3];
        ends[index] = Some(true);
        assert!(is_results_window(Some(true), Some(false), ends));
    }
}
#[test]
fn hidden_or_unknown_panels_never_authorize_exit() {
    assert!(!is_results_window(
        Some(false),
        Some(false),
        [Some(true); 3]
    ));
    assert!(!is_results_window(Some(true), None, [Some(true); 3]));
    assert!(!is_results_window(Some(true), Some(false), [None; 3]));
}

#[test]
fn tournament_page_counts_as_results_before_classic_panels_appear() {
    assert!(is_results_window(
        Some(true),
        Some(false),
        [Some(false), Some(false), Some(false), Some(true)]
    ));
    assert!(!is_results_window(
        Some(true),
        Some(true),
        [Some(false), Some(false), Some(false), Some(true)]
    ));
}

#[test]
fn reward_window_keeps_result_processing_alive_after_end_panels_hide() {
    assert!(is_results_window(
        Some(true),
        Some(false),
        [
            Some(false),
            Some(false),
            Some(false),
            Some(false),
            Some(true)
        ]
    ));
    assert!(!is_results_window(
        Some(false),
        Some(true),
        [
            Some(false),
            Some(false),
            Some(false),
            Some(false),
            Some(true)
        ]
    ));
}

#[test]
fn only_explicit_start_ui_allows_entering_a_match() {
    assert!(is_briefing_window(Some(false), Some(true)));
    assert!(!is_briefing_window(Some(true), Some(true)));
    assert!(!is_briefing_window(None, Some(true)));
    assert!(!is_briefing_window(Some(false), None));
}
