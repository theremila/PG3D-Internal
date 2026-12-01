use super::JumpGate;

#[test]
fn holding_space_does_not_rearm_double_jump_every_frame() {
    let mut gate = JumpGate::default();
    assert!(gate.allow_double_jump(1, true));
    assert!(gate.allow_double_jump(1, true));
    assert!(!gate.allow_double_jump(2, true));
    assert!(!gate.allow_double_jump(3, true));
    assert!(gate.allow_double_jump(4, false));
    assert!(gate.allow_double_jump(5, true));
    assert!(!gate.allow_double_jump(6, true));
}
