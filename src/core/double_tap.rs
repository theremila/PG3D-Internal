use std::cell::Cell;

thread_local! {
    static EMITTING: Cell<bool> = const { Cell::new(false) };
    static SECOND_SHOT: Cell<bool> = const { Cell::new(false) };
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

pub struct SecondShotGuard {
    previous: bool,
    _thread: std::marker::PhantomData<std::rc::Rc<()>>,
}

impl SecondShotGuard {
    pub fn enter() -> Self {
        Self {
            previous: SECOND_SHOT.replace(true),
            _thread: std::marker::PhantomData,
        }
    }
}

impl Drop for SecondShotGuard {
    fn drop(&mut self) {
        SECOND_SHOT.set(self.previous);
    }
}

pub fn is_second_shot() -> bool {
    SECOND_SHOT.get()
}

/// Duplicate an accepted native emission synchronously, at most once across nested paths.
/// Marks the second emission with `is_second_shot() == true` so silent aim can switch targets.
pub fn dispatch_pair(enabled: bool, can_repeat: impl FnOnce() -> bool, mut emit: impl FnMut()) {
    let scope = EmissionScope::enter();
    emit();
    if enabled && scope.outermost() && can_repeat() {
        let _second = SecondShotGuard::enter();
        emit();
    }
}
