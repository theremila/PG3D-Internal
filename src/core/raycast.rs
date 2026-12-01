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
#[path = "../../tests/aim/raycast.rs"]
mod tests;
