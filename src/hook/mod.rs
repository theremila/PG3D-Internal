pub mod dx11;
pub mod gameplay;
pub mod input;

pub use dx11::RenderLoop;

pub fn eject_cleanly() {
    gameplay::uninstall();
    hudhook::eject();
}
