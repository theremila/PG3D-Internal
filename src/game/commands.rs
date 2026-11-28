//! The render thread publishes intent; game-thread hooks read it. No engine calls.
use crate::unity::Vec3;
use parking_lot::RwLock;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

static FIRE_TARGET: OnceLock<RwLock<Option<Instant>>> = OnceLock::new();
static VIEW_TARGET: OnceLock<RwLock<Option<(Vec3, f32, Instant)>>> = OnceLock::new();
static SILENT_TARGET: OnceLock<RwLock<Option<(Vec3, Vec3)>>> = OnceLock::new();

pub fn set_fire_target(active: bool) {
    *FIRE_TARGET.get_or_init(|| RwLock::new(None)).write() = active.then(Instant::now);
}
pub fn fire_target_recent() -> bool {
    FIRE_TARGET
        .get_or_init(|| RwLock::new(None))
        .read()
        .is_some_and(|updated| updated.elapsed() < Duration::from_millis(100))
}
pub fn set_view_target(target: Option<(Vec3, f32)>) {
    *VIEW_TARGET.get_or_init(|| RwLock::new(None)).write() =
        target.map(|(position, factor)| (position, factor, Instant::now()));
}
pub fn view_target() -> Option<(Vec3, f32, Instant)> {
    *VIEW_TARGET.get_or_init(|| RwLock::new(None)).read()
}
pub fn set_silent_target(target: Option<(Vec3, Vec3)>) {
    *SILENT_TARGET.get_or_init(|| RwLock::new(None)).write() = target;
}
pub fn silent_target() -> Option<(Vec3, Vec3)> {
    *SILENT_TARGET.get_or_init(|| RwLock::new(None)).read()
}
