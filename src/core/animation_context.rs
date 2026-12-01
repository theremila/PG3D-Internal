use std::cell::Cell;

thread_local! {
    static CONTROL: Cell<usize> = const { Cell::new(0) };
}

pub fn applies_to(control: usize) -> bool {
    control != 0 && CONTROL.with(|current| current.get() == control)
}

pub fn with_control<T>(control: usize, action: impl FnOnce() -> T) -> T {
    struct Restore(usize);
    impl Drop for Restore {
        fn drop(&mut self) {
            CONTROL.with(|current| current.set(self.0));
        }
    }
    let _restore = Restore(CONTROL.with(|current| current.replace(control)));
    action()
}

#[cfg(test)]
#[path = "../../tests/visuals/animation_context.rs"]
mod tests;
