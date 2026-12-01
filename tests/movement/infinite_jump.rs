use super::*;
#[test]
fn every_new_press_adds_a_jump_without_requiring_ground() {
    let mut jump = InfiniteJump::default();
    assert!(jump.apply(-0.2, 0.02, 1, false, true) > 0.0);
    jump.apply(-0.2, 0.02, 2, false, false);
    assert!(jump.apply(-0.2, 0.02, 3, false, true) > 0.0);
}
#[test]
fn ground_and_duplicate_moves_preserve_native_motion() {
    let mut jump = InfiniteJump::default();
    assert_eq!(jump.apply(0.01, 0.02, 1, true, true), 0.01);
    assert_eq!(jump.apply(-0.2, 0.02, 1, false, true), -0.2);
}
