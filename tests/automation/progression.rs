use super::*;
#[test]
fn content_dialog_advances_before_closing_road() {
    assert_eq!(
        progression_step(Some(true), Some(false), Some(100), Some(100)),
        ProgressionStep::CloseInfo
    );
}
#[test]
fn unfinished_or_unknown_progress_never_closes() {
    for animating in [None, Some(true)] {
        assert_eq!(
            progression_step(Some(false), animating, Some(100), Some(100)),
            ProgressionStep::Wait
        );
    }
    assert_eq!(
        progression_step(Some(false), Some(false), Some(99), Some(100)),
        ProgressionStep::Wait
    );
    assert_eq!(
        progression_step(None, Some(false), Some(100), Some(100)),
        ProgressionStep::Wait
    );
    assert_eq!(
        progression_step(Some(false), Some(false), None, Some(100)),
        ProgressionStep::Wait
    );
}
#[test]
fn completed_native_progress_allows_normal_back_handler() {
    assert_eq!(
        progression_step(Some(false), Some(false), Some(100), Some(100)),
        ProgressionStep::CloseRoad
    );
}
