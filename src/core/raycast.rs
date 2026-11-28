//! Thread-local scope for internal physics queries; never redirect these as shots.
use std::{cell::Cell, marker::PhantomData, rc::Rc};

thread_local! { static INTERNAL: Cell<bool> = const { Cell::new(false) }; }

pub struct InternalRaycastGuard {
    previous: bool,
    _thread: PhantomData<Rc<()>>,
}

impl InternalRaycastGuard {
    pub fn enter() -> Self {
        Self {
            previous: INTERNAL.replace(true),
            _thread: PhantomData,
        }
    }
}

pub fn is_internal() -> bool {
    INTERNAL.get()
}

impl Drop for InternalRaycastGuard {
    fn drop(&mut self) {
        INTERNAL.set(self.previous);
    }
}

#[cfg(test)]
mod tests {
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
}
