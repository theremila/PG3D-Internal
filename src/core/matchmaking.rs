//! Start/briefing and end-of-match panels share the same table controller.
pub fn is_results_window<const N: usize>(
    finished: Option<bool>,
    start: Option<bool>,
    ends: [Option<bool>; N],
) -> bool {
    finished == Some(true) && start == Some(false) && ends.contains(&Some(true))
}
/// GMH's menu IDs differ from Rilisoft's gameplay IDs. Tournament is GMH 39.
pub fn hub_mode_for_game(mode: i32) -> Option<i32> {
    match mode {
        0 => Some(2),
        2 => Some(1),
        19 => Some(17),
        20 => Some(21),
        31 => Some(22),
        35 => Some(39),
        _ => None,
    }
}
pub fn selected_mode_ready(
    expected: i32,
    selected: Option<i32>,
    custom_mode: Option<i32>,
    visible: Option<bool>,
) -> bool {
    (selected == Some(expected) || custom_mode == Some(expected)) && visible == Some(true)
}
#[cfg(test)]
#[path = "../../tests/automation/matchmaking.rs"]
mod tests;

pub fn is_briefing_window(finished: Option<bool>, start: Option<bool>) -> bool {
    finished == Some(false) && start == Some(true)
}
