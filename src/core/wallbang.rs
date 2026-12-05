//! Wallbang query authorization is scoped to native attack execution on one thread.
use std::{cell::Cell, marker::PhantomData, rc::Rc};

thread_local! { static DEPTH: Cell<usize> = const { Cell::new(0) }; }

/// Nestable authorization. A disabled inner scope temporarily suspends filtering.
/// Keep guards in lexical (LIFO) order, including across nested native emissions.
#[must_use]
pub struct AttackScope {
    previous: usize,
    _thread: PhantomData<Rc<()>>,
}

impl AttackScope {
    pub fn enter(enabled: bool) -> Self {
        let previous = DEPTH.get();
        DEPTH.set(if enabled {
            previous.checked_add(1).unwrap_or(0)
        } else {
            0
        });
        Self {
            previous,
            _thread: PhantomData,
        }
    }
}

pub fn active() -> bool {
    DEPTH.get() != 0 && !crate::core::raycast::is_internal()
}

impl Drop for AttackScope {
    fn drop(&mut self) {
        DEPTH.set(self.previous);
    }
}
