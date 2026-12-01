pub mod dx11;
pub mod gameplay;
pub mod input;

pub use dx11::RenderLoop;

/// Never wait for a main-thread cleanup callback from a render/WndProc callback.
pub fn eject_cleanly() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static PENDING: AtomicBool = AtomicBool::new(false);
    if PENDING.swap(true, Ordering::AcqRel) {
        return;
    }
    std::thread::spawn(|| {
        if gameplay::uninstall() {
            hudhook::eject();
        } else {
            PENDING.store(false, Ordering::Release);
        }
    });
}
