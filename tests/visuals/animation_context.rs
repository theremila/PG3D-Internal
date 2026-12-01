use super::*;

#[test]
fn override_is_limited_to_matching_control_and_scope() {
    assert!(!applies_to(17));
    with_control(17, || {
        assert!(applies_to(17));
        assert!(!applies_to(18));
        with_control(18, || assert!(applies_to(18)));
        assert!(applies_to(17));
        assert!(!std::thread::spawn(|| applies_to(17)).join().unwrap());
    });
    assert!(!applies_to(17));
    assert!(!applies_to(0));
}

#[test]
fn unwind_restores_context() {
    let _ = std::panic::catch_unwind(|| with_control(17, || panic!("test")));
    assert!(!applies_to(17));
}
