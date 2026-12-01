use super::*;

#[test]
fn nested_queries_restore_state_and_leave_other_threads_unaffected() {
    assert!(!is_internal());
    {
        let _outer = InternalRaycastGuard::enter();
        {
            let _inner = InternalRaycastGuard::enter();
            assert!(is_internal());
        }
        assert!(is_internal());
        assert!(!std::thread::spawn(is_internal).join().unwrap());
    }
    assert!(!is_internal());
}
