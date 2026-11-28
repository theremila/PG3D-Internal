//! The game thread owns snapshot updates; render consumers only hold a read guard.
use super::entities::EspSnapshot;
use parking_lot::RwLock;
use std::sync::OnceLock;

static SNAPSHOT: OnceLock<RwLock<EspSnapshot>> = OnceLock::new();
pub fn snapshot_lock() -> &'static RwLock<EspSnapshot> {
    SNAPSHOT.get_or_init(|| RwLock::new(EspSnapshot::default()))
}
