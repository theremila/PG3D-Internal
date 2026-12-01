use std::cell::Cell;

thread_local! {
    static EMITTING: Cell<bool> = const { Cell::new(false) };
}

pub struct EmissionScope {
    nested: bool,
    _thread: std::marker::PhantomData<std::rc::Rc<()>>,
}
impl EmissionScope {
    pub fn enter() -> Self {
        Self {
            nested: EMITTING.replace(true),
            _thread: std::marker::PhantomData,
        }
    }
    pub fn outermost(&self) -> bool {
        !self.nested
    }
}

impl Drop for EmissionScope {
    fn drop(&mut self) {
        EMITTING.set(self.nested);
    }
}

/// Duplicate an accepted native emission synchronously, at most once across nested paths.
pub fn dispatch_pair(enabled: bool, can_repeat: impl FnOnce() -> bool, mut emit: impl FnMut()) {
    let scope = EmissionScope::enter();
    emit();
    if enabled && scope.outermost() && can_repeat() {
        emit();
    }
}
