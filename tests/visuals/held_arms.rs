use super::*;
#[test]
fn replace_running_arms_only_with_a_complete_visible_weapon_grip() {
    assert!(use_held_arms(2, 2, 1));
    assert!(!use_held_arms(2, 1, 1));
    assert!(!use_held_arms(2, 2, 0));
    assert!(!use_held_arms(0, 0, 1));
}
